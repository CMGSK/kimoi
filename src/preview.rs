//! Sample content for the offline UI preview.

pub struct Conversation {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub initials: &'static str,
    pub color: u32,
    pub messages: &'static [Message],
}

pub struct Message {
    pub author: &'static str,
    pub initials: &'static str,
    pub color: u32,
    pub time: &'static str,
    pub body: &'static str,
}

const MARA: u32 = 0x52367a;
const ELI: u32 = 0x24576a;
pub const YOU: u32 = 0x2f4575;
pub const SESSION_NAME: &str = "Jamie Diaz";
pub const SESSION_INITIALS: &str = "JD";

pub const PERSONAL_CHATS: &[Conversation] = &[
    Conversation {
        id: "mara",
        title: "Mara Chen",
        subtitle: "Direct chat",
        initials: "MC",
        color: MARA,
        messages: &[
            Message {
                author: "Mara Chen",
                initials: "MC",
                color: MARA,
                time: "09:12",
                body: "Morning! I moved the onboarding sketches into the shared folder.",
            },
            Message {
                author: "Mara Chen",
                initials: "MC",
                color: MARA,
                time: "09:13",
                body: "I left a note on the first screen about where people were getting stuck.",
            },
            Message {
                author: "You",
                initials: SESSION_INITIALS,
                color: YOU,
                time: "09:18",
                body: "Thanks. I’ll go through them before the studio check-in.",
            },
        ],
    },
    Conversation {
        id: "eli",
        title: "Eli Navarro",
        subtitle: "Direct chat",
        initials: "EN",
        color: ELI,
        messages: &[Message {
            author: "Eli Navarro",
            initials: "EN",
            color: ELI,
            time: "10:04",
            body: "I’ll bring the accessibility notes to the review tomorrow.",
        }],
    },
];

const GROUP_CHATS: &[Conversation] = &[Conversation {
    id: "studio-check-in",
    title: "Studio check-in",
    subtitle: "Group chat",
    initials: "SC",
    color: 0x403157,
    messages: &[Message {
        author: "Mara Chen",
        initials: "MC",
        color: MARA,
        time: "09:00",
        body: "The studio check-in starts at eleven. Bring one thing you’d like feedback on.",
    }],
}];

const COMMUNITY_CHATS: &[Conversation] = &[Conversation {
    id: "product-studio",
    title: "Product Studio",
    subtitle: "Community",
    initials: "PS",
    color: 0x403157,
    messages: &[Message {
        author: "Eli Navarro",
        initials: "EN",
        color: ELI,
        time: "10:21",
        body: "The revised navigation sketches are ready for review.",
    }],
}];

pub const CHAT_GROUPS: &[(&str, &[Conversation])] = &[
    ("Personal", PERSONAL_CHATS),
    ("Groups", GROUP_CHATS),
    ("Communities", COMMUNITY_CHATS),
];

pub struct PreviewRow {
    pub title: &'static str,
    pub detail: &'static str,
    pub trailing: &'static str,
}

pub const NOTIFICATIONS: &[PreviewRow] = &[
    PreviewRow {
        title: "Mara Chen mentioned you",
        detail: "Product Studio",
        trailing: "09:18",
    },
    PreviewRow {
        title: "Eli Navarro sent a message",
        detail: "Direct chat",
        trailing: "10:04",
    },
];

pub enum CallType {
    Incoming,
    Outgoing,
    Missed,
}

pub struct CallRecord {
    pub participants: &'static [usize],
    pub kind: CallType,
    pub duration: Option<&'static str>,
    pub when: &'static str,
}

pub const CALL_HISTORY: &[CallRecord] = &[
    CallRecord {
        participants: &[0, 1],
        kind: CallType::Outgoing,
        duration: Some("18 min"),
        when: "Today",
    },
    CallRecord {
        participants: &[0],
        kind: CallType::Incoming,
        duration: Some("8 min"),
        when: "Yesterday",
    },
    CallRecord {
        participants: &[1],
        kind: CallType::Missed,
        duration: None,
        when: "Yesterday",
    },
    CallRecord {
        participants: &[1],
        kind: CallType::Outgoing,
        duration: Some("4 min"),
        when: "Monday",
    },
];
