pub struct Check {
    pub title: &'static str,
    pub detail: &'static str,
}

pub struct Block {
    pub title: &'static str,
    pub checks: &'static [Check],
}

pub const VERSION: &str = "v0.1";
pub const DATE: &str = "2026-12-06";
pub const DATE_LABEL: &str = "6 December 2026";
pub const PDF: &str = "/files/founder-checklist-v0.1.pdf";

pub const PROMPT: &str =
    "You are helping me run the \"AI Agents Safety - Founder Checklist\". I am not technical.
First ask me which AI tools my company uses. Then go through the checks one at a time.
For each check: explain in two sentences what it means for my company, tell me where
to find the setting in my tools, and record my answer as yes or no.
At the end, list my \"no\" answers sorted by risk, with the first step to fix each one.
Never ask me for passwords, API keys or customer data.";

pub static STARTER: &[Check] = &[
    Check {
        title: "Use company accounts, on a business plan when you can.",
        detail: "Business plans of the main assistants do not train on your data by default and give you an admin console. Personal accounts leave the company's data in someone's private account.",
    },
    Check {
        title: "Turn off model training on any personal plan used for work.",
        detail: "ChatGPT: Settings, Data Controls, \"Improve the model for everyone\". Claude: Settings, Privacy. Other tools have a similar switch.",
    },
    Check {
        title: "Write the one rule everyone keeps: what never goes into an AI tool.",
        detail: "For example passwords and keys, customer personal data, health data, contracts under NDA.",
    },
    Check {
        title: "Start with uses that read and draft, before uses that act.",
        detail: "Drafting and summarising come first. Connecting the assistant to email, files, CRM or code comes after this checklist.",
    },
    Check {
        title: "Name one person who owns AI tools.",
        detail: "Anyone who wants to add a tool or connect it to company data asks them first.",
    },
];

pub static BLOCKS: &[Block] = &[
    Block {
        title: "1. Know what you use",
        checks: &[
            Check {
                title: "You have a list of every AI tool used in the company, paid or free.",
                detail: "Include browser extensions, meeting note-takers and AI features inside tools you already pay for. Ask the team, and check card expenses.",
            },
            Check {
                title: "Each tool on the list has an owner.",
                detail: "One named person who decides how it is set up and who may use it.",
            },
            Check {
                title: "You know which tools are connected to company systems.",
                detail: "Look for \"connectors\", \"apps\", \"integrations\" or \"MCP servers\": email, files, calendar, CRM, chat, code. Each connection lets the AI read, and sometimes act.",
            },
            Check {
                title: "People use company accounts for work, not personal ones.",
                detail: "When someone leaves, a personal account leaves with your data in it.",
            },
        ],
    },
    Block {
        title: "2. Protect your data",
        checks: &[
            Check {
                title: "Model training is off, or you are on a business plan that does not train on your data.",
                detail: "Consumer plans may train on your chats unless you switch it off. On Claude's consumer plans, allowing training also extends how long chats are kept, from 30 days to 5 years.",
            },
            Check {
                title: "Everyone knows what never goes into an AI tool, and the rule is written down.",
                detail: "Passwords and keys, customer personal data, health data, confidential contracts.",
            },
            Check {
                title: "Shared chat links are reviewed and old ones deleted.",
                detail: "Anyone with the link can read a shared conversation.",
            },
            Check {
                title: "You know what each assistant remembers about you, and you review it.",
                detail: "Memory features keep details from past chats and reuse them later.",
            },
            Check {
                title: "Every AI account uses strong authentication, and nobody shares a login.",
                detail: "Two-factor authentication at least; single sign-on on business plans.",
            },
        ],
    },
    Block {
        title: "3. Limit what agents can do",
        checks: &[
            Check {
                title: "Each connection has the least access it needs.",
                detail: "Read-only where possible, one folder rather than the whole drive, one channel rather than the whole chat.",
            },
            Check {
                title: "Actions that cannot be undone ask a person first.",
                detail: "Sending an email, deleting, paying, publishing, changing production. Never use \"auto-approve\" modes on company data.",
            },
            Check {
                title: "Connectors, plugins and extensions come only from vendors you trust, and unused ones are removed.",
                detail: "A connector can change what the AI does at its next update. Review the list every month.",
            },
            Check {
                title: "Agents never use an admin account or someone's main password.",
                detail: "Give each agent its own limited access, and a spending limit on any API key.",
            },
            Check {
                title: "Coding agents work on a copy, and a person reviews before anything ships.",
                detail: "A separate branch, a pull request, tests that must pass. Never direct changes to production.",
            },
        ],
    },
    Block {
        title: "4. Watch for poisoned inputs",
        checks: &[
            Check {
                title: "Your team knows an AI can be hijacked by text it reads.",
                detail: "A web page, an email, a document or a ticket can hide instructions the AI then follows. This is called prompt injection, and no tool fully prevents it.",
            },
            Check {
                title: "No agent combines your private data, outside content and a way to send data out.",
                detail: "This mix is the \"lethal trifecta\": an attacker plants instructions in outside content, and the agent sends your data away. If an agent has all three, remove one.",
            },
            Check {
                title: "AI browsers and browser agents are kept away from sensitive accounts.",
                detail: "Use them on low-stakes tasks, in a separate browser profile without your bank, admin or customer accounts logged in.",
            },
        ],
    },
    Block {
        title: "5. Keep a person in the loop and a way back",
        checks: &[
            Check {
                title: "A person checks AI output before it reaches customers, contracts, money or production.",
                detail: "AI errors sound confident. The person who ships it answers for it.",
            },
            Check {
                title: "You can see what each agent did.",
                detail: "Activity history, logs or audit trail, kept for at least a few weeks.",
            },
            Check {
                title: "You can stop an agent and cut its access within 5 minutes.",
                detail: "Know where to disconnect each connector and revoke each key. Try it once.",
            },
            Check {
                title: "Anything an agent can change is backed up, and a restore has been tested.",
                detail: "Files, databases, code. A mistake you can undo is a cheap mistake.",
            },
        ],
    },
    Block {
        title: "6. People and rules",
        checks: &[
            Check {
                title: "A one-page AI policy is shared with the team.",
                detail: "Allowed tools, forbidden data, who to ask before adding a tool or a connection.",
            },
            Check {
                title: "Everyone using AI got a short training, and you kept a record.",
                detail: "The EU AI Act asks companies that use AI to take measures supporting their staff's AI literacy (Article 4).",
            },
            Check {
                title: "Sensitive uses are spotted and get advice before going live.",
                detail: "Hiring and HR decisions, credit scoring, education, access to essential services, critical infrastructure, biometrics. These are high-risk areas under the EU AI Act, with obligations applying from 2 December 2027.",
            },
        ],
    },
];

pub static SCORES: &[(&str, &str, &str)] = &[
    (
        "20 to 24",
        "Ahead of 80%* of companies",
        "Run the latest version at least every month, ideally every Friday afternoon (30 to 45 minutes), and after each new tool or connection: AI tools change fast, so check often",
    ),
    (
        "12 to 19",
        "A solid base with open doors",
        "Fix blocks 3 and 4 first: they turn small mistakes into incidents",
    ),
    (
        "0 to 11",
        "Exposed",
        "This week: the 5 starter checks and block 2",
    ),
];

pub static FIX_FIRST: &[&str] = &[
    "Irreversible actions without a human (block 3)",
    "An agent with the lethal trifecta (block 4)",
    "Model training on, with company data in personal accounts (block 2)",
    "Connections nobody listed (block 1)",
];

pub static NOT_ENOUGH: &[&str] = &[
    "Agents are connected to customer data, money or production",
    "Coding agents ship code every week",
    "A check is unclear, or the answer is \"we don't know\"",
    "You found a sensitive use (block 6)",
    "You had an incident or a near miss",
];

pub enum Part {
    Text(&'static str),
    Link(&'static str, &'static str),
}

pub static SOURCES: &[&[Part]] = &[
    &[
        Part::Link(
            "OWASP Top 10 for Agentic Applications 2026",
            "https://genai.owasp.org/top-10-for-agentic-applications-2026/",
        ),
        Part::Text(
            ", published 9 December 2025: goal hijack, tool misuse, identity and privilege abuse, agentic supply chain",
        ),
    ],
    &[
        Part::Link(
            "The lethal trifecta for AI agents",
            "https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/",
        ),
        Part::Text(", Simon Willison, 16 June 2025"),
    ],
    &[
        Part::Link(
            "Anthropic: updates to consumer terms",
            "https://www.anthropic.com/news/updates-to-our-consumer-terms",
        ),
        Part::Text(" and "),
        Part::Link(
            "Claude data usage",
            "https://docs.claude.com/en/docs/claude-code/data-usage",
        ),
        Part::Text(": training choice and retention on Free, Pro and Max plans"),
    ],
    &[
        Part::Link(
            "ChatGPT data controls",
            "https://www.nobledesktop.com/learn/ai/data-privacy-in-chatgpt",
        ),
        Part::Text(
            ": the \"Improve the model for everyone\" setting (to replace with OpenAI's own help page)",
        ),
    ],
    &[
        Part::Link(
            "EU AI Act, Article 4: AI literacy",
            "https://ai-act-service-desk.ec.europa.eu/en/ai-act/article-4",
        ),
        Part::Text(", as amended by the Digital Omnibus on AI (Regulation (EU) 2026/1744)"),
    ],
    &[
        Part::Link(
            "Digital Omnibus on AI: new high-risk dates",
            "https://www.euaiact.com/digital-omnibus-ai",
        ),
        Part::Text(": Annex III high-risk obligations from 2 December 2027"),
    ],
];
