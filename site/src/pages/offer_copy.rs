use crate::i18n::{Lang, Twins};

pub struct OfferCopy {
    pub path: &'static str,
    pub meta_description: &'static str,
    pub pitch: &'static str,
    pub book_call: &'static str,
    pub get_checklist: &'static str,
    pub illustration_alt: &'static str,
    pub familiar_title: &'static str,
    pub quotes: [&'static str; 3],
    pub familiar_close: &'static str,
    pub checklist_tier: &'static str,
    pub checklist_title: &'static str,
    pub checklist_pitch: &'static str,
    pub checklist_close: &'static str,
    pub checklist_button: &'static str,
    pub checklist_version: &'static str,
    pub tiers_title: &'static str,
    pub tiers_subtitle: &'static str,
    pub tiers: [TierCopy; 3],
    pub prices_note: &'static str,
    pub how_title: &'static str,
    pub steps: [(&'static str, &'static str); 4],
    pub not_title: &'static str,
    pub limits: [(&'static str, &'static str); 3],
    pub who_title: &'static str,
    pub portrait_alt: &'static str,
    pub who_name: &'static str,
    pub who_career: &'static str,
    pub who_past_start: &'static str,
    pub who_past_aside: &'static str,
    pub who_past_end: &'static str,
    pub faq_title: &'static str,
    pub faq: [FaqCopy; 6],
    pub final_title: &'static str,
    pub final_pitch: &'static str,
}

pub struct TierCopy {
    pub label: &'static str,
    pub name: &'static str,
    pub price: &'static str,
    pub includes: &'static [&'static str],
}

pub struct FaqCopy {
    pub question: &'static str,
    pub answer: &'static str,
    pub items: &'static [&'static str],
    pub after: &'static str,
}

pub const HOME_TWINS: Twins = Twins {
    en: "/",
    fr: "/fr/",
};

pub const STABLE_TWINS: Twins = Twins {
    en: "/ai-in-production-safely/",
    fr: "/fr/ai-in-production-safely/",
};

impl OfferCopy {
    pub fn in_lang(lang: Lang) -> &'static OfferCopy {
        match lang {
            Lang::En => &EN,
            Lang::Fr => &FR,
        }
    }
}

static EN: OfferCopy = OfferCopy {
    path: "/ai-in-production-safely/",
    meta_description: "An independent review of the AI agents your team already uses: what they can reach, what they can break, and how to fix it.",
    pitch: "An independent review of the AI agents your team already uses: what they can reach, what they can break, and how to fix it. From 3,000 € excl. VAT, one week, fully remote.",
    book_call: "Book a 30-min scoping call",
    get_checklist: "Get the free checklist",
    illustration_alt: "A hand-drawn goblin in goggles, hacking on a laptop next to a rubber duck and a stack of books reading code, build, break, repeat",
    familiar_title: "Sounds familiar?",
    quotes: [
        "\"My developers create more and more issues in the product, and they say it's due to AI.\"",
        "\"Some of my team members use AI for their jobs. Should I worry? I never paid for it.\"",
        "\"I have tools connected to AI agents, and I check every day that nothing went wrong.\"",
    ],
    familiar_close: "You are not alone: agents went into production faster than the guardrails around them.",
    checklist_tier: "Tier 0 · Free",
    checklist_title: "Start free: the founder checklist",
    checklist_pitch: "24 yes-or-no checks in 6 blocks, plus 5 to start safely if you are not using agents yet. About 45 minutes, with the AI assistant you already pay for as your guide. Updated as the field moves.",
    checklist_close: "If you never need me after that: congratulations, you did well.",
    checklist_button: "Read the checklist",
    checklist_version: "v0.1 · December 2026",
    tiers_title: "Three ways to work together",
    tiers_subtitle: "Fixed scope, fixed price. Every tier ends with support hours and progress reviews.",
    tiers: [
        TierCopy {
            label: "Tier 1 · Essential",
            name: "AI Agents Safety Review",
            price: "3,000 €",
            includes: &[
                "1 week, fully remote",
                "Up to 5 interviews with your key roles",
                "Read-only review of agent setups, repositories and CI",
                "A security check of the web apps and APIs your agents touch",
                "A report with the key fixes, presented in a 30-min call",
                "2 hours of support over 3 months",
                "1 progress review call at 3 months",
            ],
        },
        TierCopy {
            label: "Tier 2 · In depth",
            name: "Advanced AI Agents Safety Assessment",
            price: "5,000 €",
            includes: &[
                "2 weeks, remote (on-site possible, extra cost)",
                "Up to 10 interviews",
                "In-depth safety and security plan",
                "A deeper security check of the web apps and APIs your agents touch",
                "One business goal, assessed and planned",
                "Presented in a 1-hour delivery call",
                "4 hours of support over 6 months",
                "Progress review calls at 3 and 6 months",
            ],
        },
        TierCopy {
            label: "Tier 3 · Hands on",
            name: "Harness your AI Agents Team",
            price: "On quote",
            includes: &[
                "An independent Staff Engineer on your scope and goal, for up to 3 months, part time",
                "Everything in Tier 2, then the harness set up toward an advanced business goal",
                "AI governance and compliance, with your lawyer or DPO",
                "Regular syncs, a final report and the action plan",
                "8 hours of support over 12 months",
                "4 quarterly progress review calls",
                "Champagne when the goal is reached",
            ],
        },
    ],
    prices_note: "Prices excl. VAT · TVA non applicable, art. 293 B du CGI.",
    how_title: "How it works",
    steps: [
        (
            "Scoping call",
            "30 minutes, free. We check that a review is the right tool, and pick the tier.",
        ),
        (
            "Review",
            "1 to 2 weeks (longer for Tier 3): interviews, a read-only look at how your agents are set up, and a security check of what they touch.",
        ),
        (
            "Readout",
            "The report and the plan, walked through on a call, fixes in priority order.",
        ),
        (
            "Follow-up",
            "Support hours and quarterly progress reviews, for 3 to 12 months.",
        ),
    ],
    not_title: "What it is not",
    limits: [
        (
            "Not a pentest",
            "A time-boxed security check of what your agents touch, not a full intrusion test. Probes are non-destructive, outside production when possible, and run with your written authorisation.",
        ),
        (
            "Not legal advice",
            "Tiers 1 and 2 flag governance and compliance risks. The in-depth work is Tier 3, with your lawyer or DPO.",
        ),
        (
            "Not hours sold",
            "You set the scope and the goal; I set my pace. You pay for a result.",
        ),
    ],
    who_title: "Who you will work with",
    portrait_alt: "Aurel Estoup in his Halloween beanie and hoodie, smiling",
    who_name: "Aurel Estoup, a.k.a. Maeevick. Freelance Staff and Security Engineer.",
    who_career: "15+ years across full-stack web, platform, data pipelines, security and product leadership (CTO/CTPO). Lean, Extreme Programming and DevSecOps practitioner. Bug bounty hunter on HackerOne, Intigriti and YesWeHack.",
    who_past_start: "Former archaeologist ",
    who_past_aside: "(digging through legacy and security layers is still the job)",
    who_past_end: ". Working remotely from near Nantes, in French or English. The beanie comes to every call.",
    faq_title: "Questions",
    faq: [
        FaqCopy {
            question: "Do you need access to production?",
            answer: "No. Read-only access to agent setups, repositories and CI is enough. I never ask for production secrets.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "Is it confidential?",
            answer: "Yes. We sign an NDA before the review, or before the scoping call if you prefer.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "Which AI tools do you cover?",
            answer: "All of them: ChatGPT, Claude, Le Chat, Gemini, Copilot, coding agents, custom agents and MCP servers.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "French or English?",
            answer: "Both, for the calls and for the report.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "How do payment and VAT work?",
            answer: "Prices are excluding VAT, and VAT does not apply (art. 293 B du CGI).",
            items: &[
                "One third when you sign the quote. The mission starts once it is paid.",
                "The rest on delivery, payable within 30 days.",
                "Tier 3 missions of 4 weeks or more: the rest is split monthly.",
                "Extra support hours: paid upfront.",
                "On-site travel: invoiced monthly.",
            ],
            after: "Bank transfer by default; card or SEPA debit if you prefer.",
        },
        FaqCopy {
            question: "We are just starting with AI. Is this for us?",
            answer: "Not yet: a review needs something to review. Start with the free checklist. On the scoping call I can point you to the right people, or propose a custom start.",
            items: &[],
            after: "",
        },
    ],
    final_title: "Know where you stand in one week.",
    final_pitch: "30 minutes to check whether a review fits. No commitment.",
};

static FR: OfferCopy = OfferCopy {
    path: "/fr/ai-in-production-safely/",
    meta_description: "Une revue indépendante des agents IA que ton équipe utilise déjà\u{a0}: ce qu'ils peuvent atteindre, ce qu'ils peuvent casser, et comment réparer.",
    pitch: "Une revue indépendante des agents IA que ton équipe utilise déjà\u{a0}: ce qu'ils peuvent atteindre, ce qu'ils peuvent casser, et comment réparer. À partir de 3\u{a0}000\u{a0}€ HT, une semaine, 100\u{a0}% à distance.",
    book_call: "Réserve un appel de 30\u{a0}min",
    get_checklist: "Récupère la checklist gratuite",
    illustration_alt: "Un gobelin dessiné à la main, lunettes sur le front, en plein hacking sur son ordi, à côté d'un canard en plastique et d'une pile de livres\u{a0}: code, build, break, repeat",
    familiar_title: "Ça te parle\u{a0}?",
    quotes: [
        "«\u{a0}Mes devs créent de plus en plus de bugs dans le produit, et ils disent que c'est à cause de l'IA.\u{a0}»",
        "«\u{a0}Des gens de mon équipe utilisent l'IA pour bosser. Je dois m'inquiéter\u{a0}? Je n'ai jamais rien payé pour ça.\u{a0}»",
        "«\u{a0}J'ai des outils branchés sur des agents IA, et je vérifie tous les jours que rien n'a dérapé.\u{a0}»",
    ],
    familiar_close: "Tu n'es pas seul\u{a0}: les agents sont arrivés en prod plus vite que les garde-fous.",
    checklist_tier: "Niveau 0 · Gratuit",
    checklist_title: "Commence gratuitement\u{a0}: la checklist fondateur",
    checklist_pitch: "24 questions en oui ou non, en 6 blocs, plus 5 pour bien démarrer si tu n'utilises pas encore d'agents. Environ 45 minutes, avec l'assistant IA que tu paies déjà comme guide. Mise à jour au fil de l'actu.",
    checklist_close: "Si tu n'as plus jamais besoin de moi après ça\u{a0}: bravo, tu as bien fait.",
    checklist_button: "Lire la checklist",
    checklist_version: "v0.1 · décembre 2026 · en anglais",
    tiers_title: "Trois façons de bosser ensemble",
    tiers_subtitle: "Périmètre fixe, prix fixe. Chaque niveau se termine par des heures de support et des points d'étape.",
    tiers: [
        TierCopy {
            label: "Niveau 1 · Essentiel",
            name: "AI Agents Safety Review",
            price: "3\u{a0}000\u{a0}€",
            includes: &[
                "1 semaine, 100\u{a0}% à distance",
                "Jusqu'à 5 entretiens avec tes rôles clés",
                "Revue en lecture seule des configs d'agents, des dépôts et de la CI",
                "Une vérification de sécurité des applis web et des API que tes agents touchent",
                "Un rapport avec les correctifs clés, présenté en 30\u{a0}min",
                "2\u{a0}h de support sur 3 mois",
                "1 point d'étape à 3 mois",
            ],
        },
        TierCopy {
            label: "Niveau 2 · En profondeur",
            name: "Advanced AI Agents Safety Assessment",
            price: "5\u{a0}000\u{a0}€",
            includes: &[
                "2 semaines, à distance (sur site possible, en supplément)",
                "Jusqu'à 10 entretiens",
                "Un plan de sûreté et de sécurité approfondi",
                "Une vérification de sécurité plus poussée des applis web et des API que tes agents touchent",
                "Un objectif business, évalué et planifié",
                "Présenté lors d'une restitution d'1\u{a0}h",
                "4\u{a0}h de support sur 6 mois",
                "Points d'étape à 3 et 6 mois",
            ],
        },
        TierCopy {
            label: "Niveau 3 · Les mains dedans",
            name: "Harness your AI Agents Team",
            price: "Sur devis",
            includes: &[
                "Un Staff Engineer indépendant sur ton périmètre et ton objectif, jusqu'à 3 mois, à temps partiel",
                "Tout le niveau 2, puis le harnais mis en place pour un objectif business ambitieux",
                "Gouvernance et conformité IA, avec ton avocat ou ton DPO",
                "Des points réguliers, un rapport final et le plan d'action",
                "8\u{a0}h de support sur 12 mois",
                "4 points d'étape trimestriels",
                "Le champagne quand l'objectif est atteint",
            ],
        },
    ],
    prices_note: "Prix HT · TVA non applicable, art. 293 B du CGI.",
    how_title: "Comment ça marche",
    steps: [
        (
            "Appel de cadrage",
            "30 minutes, gratuit. On vérifie qu'une revue est le bon outil, et on choisit le niveau.",
        ),
        (
            "Revue",
            "1 à 2 semaines (plus long pour le niveau 3)\u{a0}: des entretiens, un coup d'œil en lecture seule sur la config de tes agents, et une vérification de sécurité de ce qu'ils touchent.",
        ),
        (
            "Restitution",
            "Le rapport et le plan, présentés en appel, correctifs par ordre de priorité.",
        ),
        (
            "Suivi",
            "Des heures de support et des points d'étape trimestriels, pendant 3 à 12 mois.",
        ),
    ],
    not_title: "Ce que ce n'est pas",
    limits: [
        (
            "Pas un pentest",
            "Une vérification de sécurité limitée dans le temps de ce que tes agents touchent, pas un test d'intrusion complet. Les sondes sont non destructives, hors prod quand c'est possible, et lancées avec ton autorisation écrite.",
        ),
        (
            "Pas un conseil juridique",
            "Les niveaux 1 et 2 signalent les risques de gouvernance et de conformité. Le travail de fond, c'est le niveau 3, avec ton avocat ou ton DPO.",
        ),
        (
            "Pas des heures vendues",
            "Tu fixes le périmètre et l'objectif\u{a0}; je fixe mon rythme. Tu paies un résultat.",
        ),
    ],
    who_title: "Avec qui tu vas bosser",
    portrait_alt: "Aurel Estoup avec son bonnet d'Halloween et son sweat à capuche, souriant",
    who_name: "Aurel Estoup, alias Maeevick. Freelance Staff and Security Engineer.",
    who_career: "Plus de 15 ans entre web full-stack, plateforme, pipelines de données, sécurité et direction produit (CTO/CTPO). Pratiquant Lean, Extreme Programming et DevSecOps. Bug Bounty Hunter sur HackerOne, Intigriti et YesWeHack.",
    who_past_start: "Ancien archéologue ",
    who_past_aside: "(fouiller les couches de legacy et de sécurité, c'est toujours le métier)",
    who_past_end: ". En télétravail près de Nantes, en français ou en anglais. Le bonnet est inclus.",
    faq_title: "Questions",
    faq: [
        FaqCopy {
            question: "Tu as besoin d'accéder à la prod\u{a0}?",
            answer: "Non. Un accès en lecture seule aux configs d'agents, aux dépôts et à la CI suffit. Je ne demande jamais de secrets de prod.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "C'est confidentiel\u{a0}?",
            answer: "Oui. On signe un accord de confidentialité avant la revue, ou avant l'appel de cadrage si tu préfères.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "Quels outils d'IA tu couvres\u{a0}?",
            answer: "Tous\u{a0}: ChatGPT, Claude, Le Chat, Gemini, Copilot, les agents de code, les agents maison et les serveurs MCP.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "En français ou en anglais\u{a0}?",
            answer: "Les deux, pour les appels comme pour le rapport.",
            items: &[],
            after: "",
        },
        FaqCopy {
            question: "Comment ça marche pour le paiement et la TVA\u{a0}?",
            answer: "Les prix sont hors taxes, et la TVA ne s'applique pas (art. 293 B du CGI).",
            items: &[
                "Un tiers à la signature du devis. La mission démarre une fois ce paiement reçu.",
                "Le reste à la livraison, payable sous 30 jours.",
                "Missions de niveau 3 de 4 semaines ou plus\u{a0}: le reste est réparti par mois.",
                "Heures de support en plus\u{a0}: payées d'avance.",
                "Déplacements sur site\u{a0}: facturés au mois.",
            ],
            after: "Virement par défaut\u{a0}; carte ou prélèvement SEPA si tu préfères.",
        },
        FaqCopy {
            question: "On débute avec l'IA. C'est pour nous\u{a0}?",
            answer: "Pas encore\u{a0}: une revue a besoin de quelque chose à revoir. Commence par la checklist gratuite. Pendant l'appel de cadrage, je peux t'orienter vers les bonnes personnes, ou te proposer un démarrage sur mesure.",
            items: &[],
            after: "",
        },
    ],
    final_title: "Sache où tu en es en une semaine.",
    final_pitch: "30 minutes pour voir si une revue te convient. Sans engagement.",
};
