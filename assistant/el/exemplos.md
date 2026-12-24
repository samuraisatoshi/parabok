# Παραδείγματα

Κάθε μπλοκ παρακάτω είναι μία ερώτηση με περισσότερες από μία απόπειρες. Οι αριθμοί είναι μετρήσεις. Το Git παίρνει μόνο την απόπειρα που εγκρίνει ένας άνθρωπος.

## Άνοιγμα εκστρατείας

```text
parabok init --repo .
parabok campaign create anazitisi --metric tests_passed:higher --metric latency_ms:lower
parabok seed --repo . --campaign anazitisi --path ./ypothesi --premise "η cache χωράει στον δίσκο" --assumption "ο δίσκος είναι τοπικός" --intent "λιγότερες αναγνώσεις" --agent researcher
```

Το JSON του seed φέρνει την παραλλαγή, το δέντρο, πόσα αρχεία μπήκαν και ποια ζύγιζαν περισσότερο.

## Η επόμενη υπόθεση

```text
parabok record --repo . --workspace ./ypothesi --parent PARENT_PREFIX --premise "το ευρετήριο είναι δέντρο" --assumption "τα κλειδιά είναι ταξινομημένα" --intent "συντομότερη αναζήτηση" --agent researcher --edge mutate
parabok score --repo . --key first-run --variant VARIANT_PREFIX --metric tests_passed=16 --metric latency_ms=4
```

## Να δείτε τι ακόμη συναγωνίζεται

```text
parabok context --repo . --campaign anazitisi --view summary
parabok frontier --repo . --campaign anazitisi
parabok why --repo . PROTHEMA
parabok recall --repo . --campaign anazitisi --query "δέντρο"
parabok compare --repo . PROTHEMA_A PROTHEMA_B
```

Ένα `why` υπόθεσης που ξεπεράστηκε, χωρίς `reject`, ονομάζει ποιος κέρδισε, το μέτρο, και λέει ότι το κίνητρο δεν καταγράφηκε.

## Πολλαπλές μετρήσεις της ίδιας υπόθεσης

```text
parabok score --repo . --key try-1 --variant PROTHEMA --metric tests_passed=10 --metric latency_ms=10
parabok score --repo . --key try-2 --variant PROTHEMA --metric tests_passed=1 --metric latency_ms=1
parabok score --repo . --key try-3 --variant PROTHEMA --metric tests_passed=0 --metric latency_ms=20
```

Οι δύο πρώτες είναι ασύγκριτες και μένουν στο σύνορο. Η τρίτη είναι χειρότερη και στα δύο μέτρα, φεύγει από το σύνορο και μένει στο `why`. Κάθε μέτρηση έχει δικό της κλειδί. Η επανάληψη μιας κλήσης με το ίδιο κλειδί και τους ίδιους αριθμούς δεν καταγράφει τίποτα νέο.

## Σκόπιμο κλείσιμο

```text
parabok reject --repo . --variant PROTHEMA --reason "η ακύρωση της cache σπάει με ταυτόχρονες εγγραφές"
parabok spend --repo . --campaign anazitisi --tokens 15000 --note "συνεδρία της υπόθεσης" --agent researcher
```

## Να μείνει έξω το άχρηστο

Στον σπαρμένο φάκελο, `.parabokignore`:

```text
# αναφορά
lab/reports
```

Δύο κλώνοι με το ίδιο αρχείο αφήνουν έξω τις ίδιες διαδρομές. Η διαγραφή του αρχείου αφήνει το `lab/reports` να επιστρέψει στην επόμενη σάρωση. Υποθέσεις ήδη καταγεγραμμένες δεν ξαναγράφονται.
