// The shape of one MCP tool.
// A field with an empty flag is positional.

pub struct Field {
    pub name: &'static str,
    pub flag: &'static str,
    pub kind: Kind,
    pub need: Need,
    pub about: &'static str,
}

pub enum Kind {
    Text,
    /// A hypothesis id prefix: 8 to 64 hex characters.
    Prefix,
    /// A full hypothesis id: exactly 64 hex characters.
    Hash,
    Texts,
    Prefixes,
    Choice(&'static [&'static str], Option<&'static str>),
    /// A non-negative whole number; a string of digits is accepted too.
    Whole,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Need {
    No,
    Always,
    /// Required unless the named field is given.
    Unless(&'static str),
}

/// What a runner may assume without asking: the MCP tool annotations.
pub struct Notes {
    pub read_only: bool,
    pub destructive: bool,
    pub idempotent: bool,
    pub open_world: bool,
}

pub struct Tool {
    pub name: &'static str,
    pub about: &'static str,
    pub command: &'static [&'static str],
    pub fields: &'static [Field],
    pub notes: Notes,
}

pub const READ: Notes = Notes {
    read_only: true,
    destructive: false,
    idempotent: true,
    open_world: false,
};
/// Writes new data and never overwrites or deletes.
pub const ADD: Notes = Notes {
    read_only: false,
    destructive: false,
    idempotent: false,
    open_world: false,
};
pub const ADD_ONCE: Notes = Notes {
    read_only: false,
    destructive: false,
    idempotent: true,
    open_world: false,
};
pub const DESTRUCTIVE: Notes = Notes {
    read_only: false,
    destructive: true,
    idempotent: false,
    open_world: false,
};
/// Talks to another repository the caller names.
pub const REMOTE: Notes = Notes {
    read_only: false,
    destructive: false,
    idempotent: true,
    open_world: true,
};

const fn field(name: &'static str, flag: &'static str, kind: Kind, about: &'static str) -> Field {
    Field {
        name,
        flag,
        kind,
        need: Need::No,
        about,
    }
}

pub const fn text(name: &'static str, flag: &'static str, about: &'static str) -> Field {
    field(name, flag, Kind::Text, about)
}

pub const fn prefix(name: &'static str, flag: &'static str, about: &'static str) -> Field {
    field(name, flag, Kind::Prefix, about)
}

pub const fn hash(name: &'static str, flag: &'static str, about: &'static str) -> Field {
    field(name, flag, Kind::Hash, about)
}

pub const fn texts(name: &'static str, flag: &'static str, about: &'static str) -> Field {
    field(name, flag, Kind::Texts, about)
}

pub const fn prefixes(name: &'static str, flag: &'static str, about: &'static str) -> Field {
    field(name, flag, Kind::Prefixes, about)
}

pub const fn whole(name: &'static str, flag: &'static str, about: &'static str) -> Field {
    field(name, flag, Kind::Whole, about)
}

pub const fn choice(
    name: &'static str,
    flag: &'static str,
    choices: &'static [&'static str],
    default: Option<&'static str>,
    about: &'static str,
) -> Field {
    field(name, flag, Kind::Choice(choices, default), about)
}

impl Field {
    pub const fn must(mut self) -> Self {
        self.need = Need::Always;
        self
    }

    pub const fn unless(mut self, other: &'static str) -> Self {
        self.need = Need::Unless(other);
        self
    }

    pub const fn positional(&self) -> bool {
        self.flag.is_empty()
    }
}
