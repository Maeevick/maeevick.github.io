use crate::i18n::{Lang, Twins};

pub const HOME_TWINS: Twins = Twins {
    en: "/",
    fr: "/fr/",
};

pub struct HomeCopy {
    pub path: &'static str,
    pub meta_description: &'static str,
    pub who: &'static str,
    pub title_start: &'static str,
    pub title_accent: &'static str,
    pub lead: &'static str,
    pub role: &'static str,
    pub terminal_result: &'static str,
    pub get_in_touch: &'static str,
    pub illustration_alt: &'static str,
    pub trades_eyebrow: &'static str,
    pub trades_title: &'static str,
    pub trades: [TradeCopy; 3],
    pub offer_link: &'static str,
    pub about_title: &'static str,
    pub about_intro: &'static str,
    pub about_now: &'static str,
    pub about_past_start: &'static str,
    pub about_past_aside: &'static str,
    pub about_past_end: &'static str,
    pub contact_pitch: &'static str,
}

pub struct TradeCopy {
    pub facet: &'static str,
    pub title: &'static str,
    pub pitch: &'static str,
    pub tools: &'static str,
}

impl HomeCopy {
    pub fn in_lang(lang: Lang) -> &'static HomeCopy {
        match lang {
            Lang::En => &EN,
            Lang::Fr => &FR,
        }
    }
}

static EN: HomeCopy = HomeCopy {
    path: "/",
    meta_description: "Harnessing your AI agents - secure, reliable, efficient. Aurel Estoup, a.k.a. Maeevick, Staff Engineer: full-stack, platform and security.",
    who: "Aurel Estoup, a.k.a. Maeevick",
    title_start: "AI in production. ",
    title_accent: "Safely.",
    lead: "Harnessing your AI agents - secure, reliable, efficient.",
    role: "Staff Engineer · full-stack, platform & security",
    terminal_result: " 0 goblins spotted in production",
    get_in_touch: "Get in touch",
    illustration_alt: "A hand-drawn goblin in goggles, hacking on a laptop next to a rubber duck and a stack of books reading code, build, break, repeat",
    trades_eyebrow: "One goblin, three trades",
    trades_title: "What I bring to your team",
    trades: [
        TradeCopy {
            facet: "The tinkerer",
            title: "AI-assisted engineering",
            pitch: "Harness engineering for coding agents: skills, MCP servers, evals and the checks around them. Full-stack when the product needs it.",
            tools: "Rust · TypeScript · Python · MCP",
        },
        TradeCopy {
            facet: "The scientist",
            title: "XP, Lean & AI governance",
            pitch: "Small batches, tests first, measured outcomes. Clear rules for what agents may touch, and proof they followed them.",
            tools: "TDD · pairing · continuous delivery",
        },
        TradeCopy {
            facet: "The operator",
            title: "Security & DevSecOps",
            pitch: "Bug bounty hunter on HackerOne, Intigriti and YesWeHack. Pipelines, supply chain, and the new attack surface agents bring.",
            tools: "AppSec · CI/CD · supply chain",
        },
    ],
    offer_link: "Service: AI Agents Safety Review\u{a0}→",
    about_title: "About",
    about_intro: "I'm Aurel, a.k.a. Maeevick. 15+ years across full-stack web, DevOps, data pipelines, security and product leadership, from startups to scale-ups.",
    about_now: "These days I work on putting AI agents into production without losing tests, security or sleep. I hunt bugs for fun, build small games for my kids, and write lore for a goblin universe.",
    about_past_start: "Former archaeologist ",
    about_past_aside: "(yes, really: digging through legacy layers was the training)",
    about_past_end: ". Working remotely from near Nantes, France.",
    contact_pitch: "AI agents, security, or a role on your team: write to me.",
};

static FR: HomeCopy = HomeCopy {
    path: "/fr/",
    meta_description: "Maîtrisez vos agents IA - sécurisés, fiables, efficaces. Aurel Estoup, alias Maeevick, Staff Engineer\u{a0}: full-stack, plateforme et sécurité.",
    who: "Aurel Estoup, alias Maeevick",
    title_start: "L'IA en production. ",
    title_accent: "Sereinement.",
    lead: "Maîtrisez vos agents IA - sécurisés, fiables, efficaces.",
    role: "Staff Engineer · full-stack, plateforme et sécurité",
    terminal_result: " 0 gobelin repéré en production",
    get_in_touch: "Me contacter",
    illustration_alt: "Un gobelin dessiné à la main, lunettes de soudeur sur le front, en plein hacking sur son ordinateur, à côté d'un canard en plastique et d'une pile de livres où l'on lit code, build, break, repeat",
    trades_eyebrow: "Un gobelin, trois métiers",
    trades_title: "Ce que j'apporte à votre équipe",
    trades: [
        TradeCopy {
            facet: "Le bricoleur",
            title: "Ingénierie assistée par l'IA",
            pitch: "Harness engineering pour les agents de code\u{a0}: skills, serveurs MCP, evals et les vérifications autour. Full-stack quand le produit le demande.",
            tools: "Rust · TypeScript · Python · MCP",
        },
        TradeCopy {
            facet: "Le scientifique",
            title: "XP, Lean et gouvernance de l'IA",
            pitch: "Petits lots, tests d'abord, résultats mesurés. Des règles claires sur ce que les agents peuvent toucher, et la preuve qu'ils les ont suivies.",
            tools: "TDD · pair programming · livraison continue",
        },
        TradeCopy {
            facet: "L'opérateur",
            title: "Sécurité et DevSecOps",
            pitch: "Chasseur de bugs sur HackerOne, Intigriti et YesWeHack. Pipelines, chaîne d'approvisionnement logicielle, et la nouvelle surface d'attaque qu'apportent les agents.",
            tools: "AppSec · CI/CD · supply chain",
        },
    ],
    offer_link: "Service\u{a0}: AI Agents Safety Review\u{a0}→",
    about_title: "À propos",
    about_intro: "Je suis Aurel, alias Maeevick. Plus de 15 ans entre web full-stack, DevOps, pipelines de données, sécurité et direction produit, de la startup à la scale-up.",
    about_now: "Aujourd'hui, je mets des agents IA en production sans y perdre les tests, la sécurité ni le sommeil. Je chasse les bugs pour le plaisir, je crée de petits jeux pour mes enfants, et j'écris le lore d'un univers de gobelins.",
    about_past_start: "Ancien archéologue ",
    about_past_aside: "(oui, vraiment\u{a0}: fouiller des couches de legacy, c'était l'entraînement)",
    about_past_end: ". En télétravail près de Nantes, en France.",
    contact_pitch: "Agents IA, sécurité, ou un poste dans votre équipe\u{a0}: écrivez-moi.",
};
