use std::io::{self, Write};

use clap::{Parser, Subcommand};
use rabbit_scraper::scrapers::admission::{scrape_admission, AdmissionInfo};
use rabbit_scraper::scrapers::cv::{scrape_cv, CvDetails};
use rabbit_scraper::scrapers::job_circular::{scrape_job_circular, JobCircular};
use rabbit_scraper::scrapers::product::{scrape_product, ProductInfo};

#[derive(Parser)]
#[command(name = "rabbitScraper", version, about = "Modular HTML scrapers")]
#[command(subcommand_required = false)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// E-commerce product details
    Product {
        #[arg(short, long)]
        url: String,
    },
    /// Job circular / posting
    JobCircular {
        #[arg(short, long)]
        url: String,
    },
    /// CV / profile page
    Cv {
        #[arg(short, long)]
        url: String,
    },
    /// University admission notice
    Admission {
        #[arg(short, long)]
        url: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let command = match cli.command {
        Some(c) => c,
        None => match interactive_pick_command() {
            Some(c) => c,
            None => {
                print_no_args_hint();
                return;
            }
        },
    };

    let result = match command {
        Commands::Product { url } => scrape_product(&url).await.map(Output::Product),
        Commands::JobCircular { url } => scrape_job_circular(&url).await.map(Output::JobCircular),
        Commands::Cv { url } => scrape_cv(&url).await.map(Output::Cv),
        Commands::Admission { url } => scrape_admission(&url).await.map(Output::Admission),
    };

    match result {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}

enum Output {
    Product(ProductInfo),
    JobCircular(JobCircular),
    Cv(CvDetails),
    Admission(AdmissionInfo),
}

impl std::fmt::Display for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Output::Product(info) => write!(
                f,
                "Product\n  name: {:?}\n  short_description: {:?}\n  full_description: {:?}\n  price: {:?}\n  rating: {:?}\n  image_url: {:?}",
                info.name, info.short_description, info.full_description, info.price, info.rating, info.image_url
            ),
            Output::JobCircular(j) => write!(
                f,
                "Job circular\n  title: {:?}\n  organization: {:?}\n  deadline: {:?}\n  apply_url: {:?}\n  description: {:?}",
                j.title, j.organization, j.deadline, j.apply_url, j.description
            ),
            Output::Cv(c) => write!(
                f,
                "CV / profile\n  full_name: {:?}\n  headline: {:?}\n  email: {:?}\n  phone: {:?}\n  skills: {:?}\n  experience_summary: {:?}",
                c.full_name, c.headline, c.email, c.phone, c.skills, c.experience_summary
            ),
            Output::Admission(a) => write!(
                f,
                "Admission\n  university: {:?}\n  program: {:?}\n  intake: {:?}\n  application_deadline: {:?}\n  exam_date: {:?}\n  notice_url: {:?}",
                a.university, a.program, a.intake, a.application_deadline, a.exam_date, a.notice_url
            ),
        }
    }
}

fn print_no_args_hint() {
    eprintln!("No scraper chosen. Examples:");
    eprintln!("  rabbitScraper product --url https://example.com/item");
    eprintln!("  rabbitScraper job-circular --url https://example.com/job");
    eprintln!("  rabbitScraper cv --url https://example.com/profile");
    eprintln!("  rabbitScraper admission --url https://example.edu/admission");
    eprintln!("Or run with no args and pick a mode when prompted.");
}

/// When the binary is started with no subcommand, prompt for mode and URL (exit 0 on cancel).
fn interactive_pick_command() -> Option<Commands> {
    println!("RabbitScraper — pick a mode (or pass a subcommand; see --help):");
    println!("  1) product");
    println!("  2) job-circular");
    println!("  3) cv");
    println!("  4) admission");
    print!("Enter 1–4 (empty = quit): ");
    io::stdout().flush().ok()?;
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).ok()?;
    let choice = choice.trim();
    if choice.is_empty() {
        return None;
    }
    print!("Enter URL: ");
    io::stdout().flush().ok()?;
    let mut url = String::new();
    io::stdin().read_line(&mut url).ok()?;
    let url = url.trim().to_string();
    if url.is_empty() {
        return None;
    }
    match choice {
        "1" => Some(Commands::Product { url }),
        "2" => Some(Commands::JobCircular { url }),
        "3" => Some(Commands::Cv { url }),
        "4" => Some(Commands::Admission { url }),
        _ => {
            eprintln!("Invalid choice; use 1–4 or run with e.g. `product --url ...`.");
            None
        }
    }
}
