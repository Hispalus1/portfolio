#[macro_use]
extern crate rocket;

use rocket::fs::{FileServer, relative};
use rocket::response::Redirect;
use rocket_dyn_templates::{Template, context};
use serde::Serialize;

#[derive(Serialize)]
struct Stat {
    value: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
struct Tech {
    icon: &'static str,
    name: &'static str,
    level: u8,
}

#[derive(Serialize)]
struct Project {
    title: &'static str,
    desc: &'static str,
    tags: Vec<&'static str>,
    github: &'static str,
    demo: &'static str,
    thumb: &'static str,
}

#[derive(Serialize)]
struct Experience {
    company: &'static str,
    role: &'static str,
    period: &'static str,
    desc: &'static str,
    logo: &'static str,
}

/// Data pro šablonu. `static_site` = true při exportu pro GitHub Pages
/// (formulář pak míří na FormSubmit místo na Rocket endpoint /contact).
fn page_data(static_site: bool) -> impl Serialize {
    let stats = vec![
        Stat { value: "3+",  label: "Roky praxe v robotice" },
        Stat { value: "12+", label: "Dokončené projekty" },
        Stat { value: "B2",  label: "Angličtina (FCE)" },
    ];

    let technologies = vec![
        Tech { icon: "🐍", name: "Python",           level: 85 },
        Tech { icon: "🦀", name: "Rust",             level: 65 },
        Tech { icon: "⚙️", name: "C",                level: 65 },
        Tech { icon: "#️⃣", name: "C#",               level: 60 },
        Tech { icon: "➕", name: "C++ / Vulkan",     level: 50 },
        Tech { icon: "🔩", name: "Assembly",         level: 35 },
        Tech { icon: "☕", name: "Java",             level: 30 },
        Tech { icon: "🧠", name: "PyTorch / AI",     level: 65 },
        Tech { icon: "🤖", name: "Robotika (Poppy)", level: 70 },
        Tech { icon: "🔬", name: "Embedded / FPGA",  level: 60 },
        Tech { icon: "📐", name: "Autodesk Inventor",level: 60 },
        Tech { icon: "🧊", name: "3ds Max",          level: 50 },
        Tech { icon: "🖨️", name: "PrusaSlicer / 3D tisk", level: 80 },
        Tech { icon: "🔧", name: "Git / Linux",      level: 80 },
    ];

    let experiences = vec![
        Experience {
            company: "Ostravská univerzita",
            role: "AI Specialist",
            period: "Lis 2026 — Současnost",
            desc: "Spolupráce na trénování a vývoji AI modelů pro analýzu CT snímků mozku a ultrazvukových snímků.",
            logo: "logo.png",
        },
        Experience {
            company: "Ostravská univerzita",
            role: "Technik 3D tisku & elektroniky (projekt Lerco)",
            period: "Srp 2024 — Říj 2025",
            desc: "Práce s humanoidním robotem Poppy, 3D tisk a embedded vývoj. Řídicí software pro robotické rameno a kreslícího robota včetně softwarových omezení pohybu pro ochranu mechaniky. AMD Vivado a Vitis, FPGA/PLD a nízkoúrovňový kód v C/C++. (Částečný úvazek)",
            logo: "logo.png",
        },
        Experience {
            company: "Slezská univerzita v Opavě",
            role: "Stážista robotiky — robot Poppy",
            period: "Kvě 2023 — Kvě 2024",
            desc: "Stáž zaměřená na práci s humanoidním robotem Poppy — řízení pohybu a programování pod vedením odborného vyučujícího.",
            logo: "logo2.png",
        },
    ];

    let education = vec![
        Experience {
            company: "VŠB – Technická univerzita Ostrava",
            role: "Bakalářské studium — Informatika",
            period: "Předpoklad 2027",
            desc: "Obor B0613A140014 Informatika. Aktuálně studuji.",
            logo: "",
        },
        Experience {
            company: "Střední průmyslová škola a SUPŠ Opava",
            role: "Informační technologie (maturita)",
            period: "Absolvováno",
            desc: "Obor 18-20-M/01. Maturitní předměty: matematika, angličtina, počítačové sítě, software. Maturitní práce na téma umělé inteligence (AI Maze Solver).",
            logo: "",
        },
    ];

    let projects = vec![
        Project {
            title:  "AI Maze Solver",
            desc:   "Maturitní projekt — bludiště generované a vykreslené v Rustu (Raylib), agent v PyTorch se učí najít optimální cestu pomocí reinforcement learningu.",
            tags:   vec!["Python", "PyTorch", "Rust", "Raylib", "AI"],
            github: "https://github.com/Hispalus1/AI-torch",
            demo:   "",
            thumb:  "project1.png",
        },
        Project {
            title:  "Vulkan Snake",
            desc:   "Hra Snake postavená nad vlastním Vulkan enginem v C++20 — VkBootstrap, VMA, GLFW/GLM a GLSL shadery kompilované do SPIR-V při buildu přes CMake.",
            tags:   vec!["C++20", "Vulkan", "GLSL", "CMake"],
            github: "https://github.com/Hispalus1/vulkan_snake",
            demo:   "",
            thumb:  "",
        },
        Project {
            title:  "DB2 Portal",
            desc:   "Semestrální práce — aplikace v Rustu napojená na Oracle databázi pro správu uživatelů, her a knihoven, s vlastní ORM vrstvou.",
            tags:   vec!["Rust", "Oracle", "SQL", "Databáze"],
            github: "https://github.com/Hispalus1/db2_portal",
            demo:   "",
            thumb:  "",
        },
        Project {
            title:  "Projekt 1984",
            desc:   "Self-hosted Discord-like chatovací aplikace běžící na Raspberry Pi. Zaměřená na soukromí a plnou kontrolu nad vlastními daty — žádné cloudy, žádné sledování.",
            tags:   vec!["Networking", "JavaScript", "Raspberry Pi", "Self-hosted"],
            github: "https://github.com/Hispalus1/pi-chat-voice",
            demo:   "",
            thumb:  "project2.png",
        },
    ];

    let form_action = if static_site {
        "https://formsubmit.co/luki.hrna@seznam.cz"
    } else {
        "/contact"
    };

    context! {
        title: "Portfolio — Lukáš Hrňa",
        form_action,
        stats,
        technologies,
        experiences,
        education,
        projects,
    }
}

#[get("/")]
fn index() -> Template {
    Template::render("index", page_data(false))
}

#[derive(rocket::form::FromForm)]
struct ContactForm<'r> {
    name: &'r str,
    email: &'r str,
    message: &'r str,
}

#[post("/contact", data = "<form>")]
fn contact(form: rocket::form::Form<ContactForm<'_>>) -> Redirect {
    // TODO: store to DB or send email
    println!("📬 New message from {} <{}>", form.name, form.email);
    println!("   {}", form.message);
    Redirect::to("/#contact")
}

/// `cargo run -- --export` vyrenderuje statickou verzi webu do složky dist/
fn export() -> Result<(), Box<dyn std::error::Error>> {
    use rocket_dyn_templates::tera::{Context, Tera};
    use std::{fs, path::Path};

    let tera = Tera::new("templates/**/*.tera")?;
    let html = tera.render("index.html.tera", &Context::from_serialize(page_data(true))?)?;

    let dist = Path::new("dist");
    if dist.exists() {
        fs::remove_dir_all(dist)?;
    }
    fs::create_dir_all(dist)?;
    fs::write(dist.join("index.html"), html)?;
    fs::write(dist.join(".nojekyll"), "")?;
    copy_dir(Path::new("static"), &dist.join("static"))?;
    println!("✅ Statický web vyexportován do dist/");
    Ok(())
}

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[rocket::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|a| a == "--export") {
        return export();
    }

    let _ = rocket::build()
        .mount("/", routes![index, contact])
        .mount("/static", FileServer::from(relative!("static")))
        .attach(Template::fairing())
        .launch()
        .await?;
    Ok(())
}
