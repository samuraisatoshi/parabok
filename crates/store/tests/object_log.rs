// Many processes share one object log.
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use parabok_domain::{Hash, ObjectStore};
use parabok_store::{init_repo, open_repo};

fn repo(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    init_repo(&dir).unwrap();
    dir
}

fn payload(writer: usize, n: usize) -> Vec<u8> {
    let mut bytes = format!("writer {writer} object {n} ").into_bytes();
    bytes.resize(bytes.len() + (n * 37) % 4000, b'x');
    bytes
}

// A reader that shares nothing with the store: the log must parse to its last byte.
fn parse_log(repo: &Path) -> BTreeSet<Hash> {
    let bytes = fs::read(repo.join(".parabok/objects.log")).unwrap();
    assert_eq!(&bytes[..8], b"PRBKLOG2");
    let mut seen = BTreeSet::new();
    let mut pos = 8;
    while pos < bytes.len() {
        assert!(pos + 9 <= bytes.len(), "half a header at {pos}");
        let kind = bytes[pos];
        let len = u64::from_le_bytes(bytes[pos + 1..pos + 9].try_into().unwrap()) as usize;
        assert!(pos + 9 + len <= bytes.len(), "half a record at {pos}");
        let body = &bytes[pos + 9..pos + 9 + len];
        seen.insert(match kind {
            0 => Hash::blob(body),
            1 => Hash::tree(body),
            other => panic!("kind {other} at {pos}"),
        });
        pos += 9 + len;
    }
    seen
}

#[test]
fn processes_appending_at_once_leave_a_log_that_holds_every_object() {
    let dir = repo("objlog-append");
    let expected = Arc::new(Mutex::new(BTreeSet::new()));
    let handles: Vec<_> = (0..6)
        .map(|writer| {
            let dir = dir.clone();
            let expected = Arc::clone(&expected);
            thread::spawn(move || {
                // Each opening has its own gate and connection, as a process has.
                let store = open_repo(&dir).unwrap().objects;
                for n in 0..40 {
                    let bytes = payload(writer, n);
                    let hash = store.put_blob(&bytes).unwrap();
                    expected.lock().unwrap().insert(hash);
                    // Every writer also stores the same object: the second put must be a no-op.
                    store.put_blob(b"shared by all").unwrap();
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let mut expected = expected.lock().unwrap().clone();
    expected.insert(Hash::blob(b"shared by all"));
    let found = parse_log(&dir);
    assert_eq!(found, expected);
    let store = open_repo(&dir).unwrap().objects;
    for hash in &expected {
        assert!(store.has_object(hash).unwrap());
        store.read_object(hash).unwrap();
    }
}

#[test]
fn opening_the_store_while_others_append_never_meets_half_a_record() {
    let dir = repo("objlog-open");
    let stop = Arc::new(AtomicBool::new(false));
    let start = Arc::new(Barrier::new(4));
    let writers: Vec<_> = (0..3)
        .map(|writer| {
            let dir = dir.clone();
            let start = Arc::clone(&start);
            thread::spawn(move || {
                let store = open_repo(&dir).unwrap().objects;
                start.wait();
                for n in 0..60 {
                    store.put_blob(&payload(writer, n)).unwrap();
                }
            })
        })
        .collect();
    let opener = {
        let dir = dir.clone();
        let stop = Arc::clone(&stop);
        let start = Arc::clone(&start);
        thread::spawn(move || {
            start.wait();
            let mut opened = 0;
            loop {
                open_repo(&dir).expect("an open met a half written record");
                opened += 1;
                if stop.load(Ordering::Relaxed) {
                    break;
                }
            }
            opened
        })
    };
    for handle in writers {
        handle.join().unwrap();
    }
    stop.store(true, Ordering::Relaxed);
    assert!(opener.join().unwrap() > 0);
    assert_eq!(parse_log(&dir).len(), 180);
}

#[test]
fn pack_beside_writers_and_readers_loses_nothing_and_misreads_nothing() {
    let dir = repo("objlog-pack");
    let done = Arc::new(AtomicBool::new(false));
    let start = Arc::new(Barrier::new(5));
    let told = Arc::new(Mutex::new(Vec::<(Hash, Vec<u8>)>::new()));
    let writers: Vec<_> = (0..3)
        .map(|writer| {
            let dir = dir.clone();
            let told = Arc::clone(&told);
            let start = Arc::clone(&start);
            thread::spawn(move || {
                let store = open_repo(&dir).unwrap().objects;
                start.wait();
                for n in 0..40 {
                    let bytes = payload(writer, n);
                    let hash = store.put_blob(&bytes).unwrap();
                    told.lock().unwrap().push((hash, bytes));
                }
            })
        })
        .collect();
    let packer = {
        let dir = dir.clone();
        let done = Arc::clone(&done);
        let start = Arc::clone(&start);
        thread::spawn(move || {
            let store = open_repo(&dir).unwrap().objects;
            start.wait();
            let mut runs = 0;
            loop {
                store.pack().unwrap();
                runs += 1;
                if done.load(Ordering::Relaxed) {
                    break;
                }
            }
            runs
        })
    };
    let reader = {
        let dir = dir.clone();
        let done = Arc::clone(&done);
        let told = Arc::clone(&told);
        let start = Arc::clone(&start);
        thread::spawn(move || {
            let store = open_repo(&dir).unwrap().objects;
            start.wait();
            let mut reads = 0;
            loop {
                let known = told.lock().unwrap().clone();
                for (hash, bytes) in known {
                    assert_eq!(store.get_blob(&hash).unwrap(), bytes);
                    reads += 1;
                }
                if done.load(Ordering::Relaxed) {
                    break;
                }
            }
            reads
        })
    };
    for handle in writers {
        handle.join().unwrap();
    }
    done.store(true, Ordering::Relaxed);
    assert!(packer.join().unwrap() > 0);
    reader.join().unwrap();
    let store = open_repo(&dir).unwrap().objects;
    for (hash, bytes) in told.lock().unwrap().iter() {
        assert_eq!(&store.get_blob(hash).unwrap(), bytes);
    }
    assert_eq!(told.lock().unwrap().len(), 120);
}

fn append_raw(dir: &Path, bytes: &[u8]) {
    fs::OpenOptions::new()
        .append(true)
        .open(dir.join(".parabok/objects.log"))
        .unwrap()
        .write_all(bytes)
        .unwrap();
}

fn torn_copies(dir: &Path) -> Vec<Vec<u8>> {
    fs::read_dir(dir.join(".parabok"))
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("objects.log.torn-")
        })
        .map(|entry| fs::read(entry.path()).unwrap())
        .collect()
}

#[test]
fn a_record_cut_short_by_a_dead_writer_is_cut_away_kept_and_the_store_goes_on() {
    for (name, torn) in [
        ("payload", {
            let mut bytes = vec![0u8];
            bytes.extend_from_slice(&100u64.to_le_bytes());
            bytes.extend_from_slice(b"only ten b");
            bytes
        }),
        ("header", vec![0u8, 1, 2, 3]),
    ] {
        let dir = repo(&format!("objlog-torn-{name}"));
        let store = open_repo(&dir).unwrap().objects;
        let kept = store.put_blob(b"committed before").unwrap();
        drop(store);
        let before = fs::metadata(dir.join(".parabok/objects.log"))
            .unwrap()
            .len();
        append_raw(&dir, &torn);

        let store = open_repo(&dir).unwrap().objects;
        assert_eq!(
            fs::metadata(dir.join(".parabok/objects.log"))
                .unwrap()
                .len(),
            before
        );
        assert_eq!(torn_copies(&dir), vec![torn.clone()]);
        assert_eq!(store.get_blob(&kept).unwrap(), b"committed before");
        let later = store.put_blob(b"after the cut").unwrap();
        assert_eq!(parse_log(&dir), BTreeSet::from([kept, later]));
    }
}

#[test]
fn a_whole_record_a_dead_writer_never_indexed_is_indexed_not_cut() {
    let dir = repo("objlog-orphan");
    let store = open_repo(&dir).unwrap().objects;
    store.put_blob(b"first").unwrap();
    drop(store);
    let orphan = b"written, never indexed";
    let mut record = vec![0u8];
    record.extend_from_slice(&(orphan.len() as u64).to_le_bytes());
    record.extend_from_slice(orphan);
    append_raw(&dir, &record);

    let store = open_repo(&dir).unwrap().objects;
    assert!(store.has_object(&Hash::blob(orphan)).unwrap());
    assert!(torn_copies(&dir).is_empty());
    assert_eq!(parse_log(&dir).len(), 2);
}

#[test]
fn an_unknown_kind_after_the_end_is_an_integrity_failure_and_the_file_is_left_alone() {
    let dir = repo("objlog-garbage");
    open_repo(&dir).unwrap().objects.put_blob(b"first").unwrap();
    append_raw(&dir, &[9u8; 20]);
    let before = fs::read(dir.join(".parabok/objects.log")).unwrap();
    let err = open_repo(&dir).err().expect("garbage must not open");
    assert_eq!(err.code(), parabok_domain::INTEGRITY_FAILURE);
    assert_eq!(fs::read(dir.join(".parabok/objects.log")).unwrap(), before);
    assert!(torn_copies(&dir).is_empty());
}

#[test]
fn a_log_of_0_1_2_is_upgraded_in_place_and_keeps_its_objects() {
    let dir = repo("objlog-upgrade");
    let store = open_repo(&dir).unwrap().objects;
    let hash = store.put_blob(b"made by 0.1.2").unwrap();
    drop(store);
    let path = dir.join(".parabok/objects.log");
    let mut bytes = fs::read(&path).unwrap();
    bytes[..8].copy_from_slice(b"PRBKLOG1");
    fs::write(&path, &bytes).unwrap();

    let store = open_repo(&dir).unwrap().objects;
    assert_eq!(&fs::read(&path).unwrap()[..8], b"PRBKLOG2");
    assert_eq!(store.get_blob(&hash).unwrap(), b"made by 0.1.2");
}

#[test]
fn a_log_with_another_magic_is_refused() {
    let dir = repo("objlog-magic");
    let path = dir.join(".parabok/objects.log");
    let mut bytes = fs::read(&path).unwrap();
    bytes[..8].copy_from_slice(b"PRBKLOG9");
    fs::write(&path, bytes).unwrap();
    let err = open_repo(&dir)
        .err()
        .expect("a foreign magic must not open");
    assert_eq!(err.code(), parabok_domain::INTEGRITY_FAILURE);
}
