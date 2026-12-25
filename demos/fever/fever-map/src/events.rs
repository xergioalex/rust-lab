//! What happened, and where we read it. A month of 0 means that only the year
//! is known.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Theme {
    Origin,
    Safety,
    Systems,
    Tools,
    Machines,
    Doubts,
}

impl Theme {
    pub const ALL: [Theme; 6] = [
        Theme::Origin,
        Theme::Safety,
        Theme::Systems,
        Theme::Tools,
        Theme::Machines,
        Theme::Doubts,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Origin => "origin",
            Theme::Safety => "safety",
            Theme::Systems => "systems",
            Theme::Tools => "tools",
            Theme::Machines => "machines",
            Theme::Doubts => "doubts",
        }
    }

    pub fn read(name: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|theme| theme.name() == name)
    }
}

pub struct Event {
    pub year: u16,
    pub month: u8,
    pub theme: Theme,
    pub title: &'static str,
    pub story: &'static str,
    pub source: &'static str,
}

const fn on(
    year: u16,
    month: u8,
    theme: Theme,
    title: &'static str,
    story: &'static str,
    source: &'static str,
) -> Event {
    Event {
        year,
        month,
        theme,
        title,
        story,
        source,
    }
}

const REVIEW: &str = "https://www.technologyreview.com/2023/02/14/1067869/rust-worlds-fastest-growing-programming-language/";
const WIKIPEDIA: &str = "https://en.wikipedia.org/wiki/Rust_(programming_language)";
const ANDROID: &str = "https://blog.google/security/rust-in-android-move-fast-fix-things/";

pub const EVENTS: &[Event] = &[
    on(
        2006,
        0,
        Theme::Origin,
        "A broken elevator",
        "The software of an elevator crashes, and Graydon Hoare climbs to a 21st floor on foot. At home, Hoare starts a language where that kind of mistake is harder.",
        REVIEW,
    ),
    on(
        2009,
        0,
        Theme::Origin,
        "Mozilla adopts it",
        "The company behind Firefox starts to sponsor the project.",
        REVIEW,
    ),
    on(
        2013,
        0,
        Theme::Origin,
        "The author steps down",
        "Graydon Hoare leaves the lead, and a team takes over.",
        WIKIPEDIA,
    ),
    on(
        2015,
        4,
        Theme::Safety,
        "Fearless concurrency",
        "The project explains that one idea, ownership, answers two problems: memory mistakes and data races.",
        "https://blog.rust-lang.org/2015/04/10/Fearless-Concurrency/",
    ),
    on(
        2015,
        5,
        Theme::Origin,
        "Rust 1.0",
        "The first stable version, with a promise: your code will continue to compile.",
        "https://blog.rust-lang.org/2015/05/15/Rust-1.0/",
    ),
    on(
        2016,
        9,
        Theme::Tools,
        "ripgrep",
        "A new search tool for the terminal comes out, with a very long article that measures it against its rivals.",
        "https://burntsushi.net/ripgrep/",
    ),
    on(
        2018,
        0,
        Theme::Systems,
        "Firecracker",
        "Amazon launches the small virtual machines that run Lambda, written in Rust.",
        "https://aws.amazon.com/blogs/opensource/sustainability-with-rust/",
    ),
    on(
        2020,
        2,
        Theme::Systems,
        "Discord leaves Go",
        "One of its services had a jump in latency every two minutes, because of the garbage collector. The version in Rust does not.",
        "https://discord.com/blog/why-discord-is-switching-from-go-to-rust",
    ),
    on(
        2020,
        8,
        Theme::Doubts,
        "Mozilla lets people go",
        "Mozilla lays off about 250 people, and with them the team of Servo. Rust loses its main home.",
        WIKIPEDIA,
    ),
    on(
        2021,
        2,
        Theme::Origin,
        "The Rust Foundation",
        "The language gets a home that does not depend on a single company.",
        WIKIPEDIA,
    ),
    on(
        2022,
        0,
        Theme::Systems,
        "Pingora",
        "Cloudflare replaces its proxy, with around 70% less CPU. It says itself that part of that comes from the new design, and not only from Rust.",
        "https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/",
    ),
    on(
        2023,
        0,
        Theme::Tools,
        "Zed draws like a game",
        "A code editor in Rust draws its window on the graphics card, aiming at 120 pictures per second.",
        "https://zed.dev/blog/videogame",
    ),
    on(
        2023,
        9,
        Theme::Safety,
        "An urgent need",
        "The cybersecurity agency of the United States asks for software with safe memory.",
        "https://www.cisa.gov/news-events/news/urgent-need-memory-safety-software-products",
    ),
    on(
        2024,
        2,
        Theme::Safety,
        "The White House says it too",
        "Its cyber office asks the industry to move to languages with safe memory.",
        "https://bidenwhitehouse.archives.gov/oncd/briefing-room/2024/02/26/press-release-technical-report/",
    ),
    on(
        2024,
        9,
        Theme::Safety,
        "Android, five years later",
        "Memory mistakes go from 76% of the vulnerabilities to 24%. The old code was not rewritten. The new code changed language.",
        "https://security.googleblog.com/2024/09/eliminating-memory-safety-vulnerabilities-Android.html",
    ),
    on(
        2024,
        12,
        Theme::Tools,
        "fish changes its skin",
        "The fish shell finishes its move from C++ to Rust, after about two years.",
        "https://fishshell.com/blog/rustport/",
    ),
    on(
        2025,
        3,
        Theme::Doubts,
        "TypeScript chooses Go",
        "Its new compiler does not go to Rust. The team wanted to stay close to its own code, and a garbage collector was not a problem.",
        "https://github.com/microsoft/typescript-go/discussions/411",
    ),
    on(
        2025,
        0,
        Theme::Systems,
        "Ubuntu, piece by piece",
        "Ubuntu decides to replace basic commands with versions in Rust. Its first reason is resilience and not speed.",
        "https://discourse.ubuntu.com/t/carefully-but-purposefully-oxidising-ubuntu/56995",
    ),
    on(
        2025,
        9,
        Theme::Doubts,
        "The long wait",
        "In a survey of the project, 45% of those who left Rust name the long compile times as a reason.",
        "https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results",
    ),
    on(
        2025,
        11,
        Theme::Safety,
        "Five million lines",
        "By Google’s own estimate, Android has 0.2 memory vulnerabilities per million lines of Rust, against about 1,000 in its old C and C++.",
        ANDROID,
    ),
    on(
        2025,
        12,
        Theme::Systems,
        "Linux says that it stays",
        "“Rust in the kernel is no longer experimental — it is now a core part of the kernel and is here to stay.”",
        "https://lwn.net/Articles/1049831/",
    ),
    on(
        2025,
        12,
        Theme::Doubts,
        "Windows is not being rewritten",
        "A message about replacing every line of C and C++ goes around the world. It was the goal of a research team, and not a plan for Windows.",
        "https://www.infoworld.com/article/4111553/microsoft-is-not-rewriting-windows-in-rust.html",
    ),
    on(
        2025,
        12,
        Theme::Doubts,
        "Why is uv fast?",
        "An analysis says that Rust explains only a part. Modern standards, less old baggage and parallel downloads weigh more.",
        "https://nesbitt.io/2025/12/26/how-uv-got-so-fast",
    ),
    on(
        2026,
        0,
        Theme::Tools,
        "Vite moves its engine",
        "Vite 8 replaces its two bundlers with Rolldown, in Rust.",
        "https://vite.dev/blog/announcing-vite8",
    ),
    on(
        2026,
        7,
        Theme::Origin,
        "In the top ten",
        "Rust enters the first ten places of the TIOBE index for the first time.",
        "https://www.infoworld.com/article/4193406/rust-language-rises-to-top-10-in-tiobe-popularity-index.html",
    ),
    on(
        2026,
        7,
        Theme::Machines,
        "Bun, in eleven days",
        "Agents port more than half a million lines from Zig to Rust. The reason of its author: “Compiler errors are a better feedback loop than a style guide.”",
        "https://bun.com/blog/bun-in-rust",
    ),
    on(
        2026,
        7,
        Theme::Doubts,
        "The creator of Zig answers",
        "The creator of Zig rejects that the language was the problem of Bun, and criticizes a result that nobody reviewed line by line.",
        "https://www.theregister.com/devops/2026/07/14/zig-creator-calls-buns-claude-rust-rewrite-unreviewed-slop/5270743",
    ),
    on(
        2026,
        10,
        Theme::Machines,
        "TypeScript, again",
        "The compiler that had gone to Go is ported to Rust with its own team. Some of the improvements go back to the version in Go.",
        "https://blog.cloudflare.com/typescript-rust-port",
    ),
    on(
        2026,
        12,
        Theme::Machines,
        "A language for nobody",
        "Armin Ronacher writes that Rust attracts people because an agent can check more of its own work, and that slow builds now hurt many more people.",
        "https://lucumr.pocoo.org/2026/12/13/a-language-for-nobody/",
    ),
];
