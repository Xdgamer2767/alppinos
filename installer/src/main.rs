use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let program = args.get(1).map(|s| s.as_str()).unwrap_or("install");

    match program {
        "install" => {
            println!("AlppinOS Installer - Starting installation...");
            // TODO: Run the full installation wizard
            std::process::exit(0);
        }
        "wizard" => {
            run_wizard();
        }
        "version" => {
            println!("AlppinOS Installer v1.0.0");
        }
        "help" | "--help" | "-h" => {
            show_help();
        }
        _ => {
            eprintln!("Unknown command: {}", program);
            show_help();
            process::exit(1);
        }
    }
}

fn run_wizard() {
    use gtk::prelude::*;
    use libadwaita::*;

    // Initialize GTK
    if gtk::init().is_err() {
        eprintln!("Failed to initialize GTK");
        std::process::exit(1);
    }

    let app = Adw::Application::new(Some("org.alppin.installer"), Default::default());

    app.connect_activate(|_| {
        let window = Adw::ApplicationWindow::new(app);
        window.set_title(Some("AlppinOS Installer"));
        window.set_default_size(800, 600);
        window.set_body(Some(&Wizard::new()));
        window.present();
    });

    app.run();
}

fn show_help() {
    println!("AlppinOS Installer");
    println!("Usage: alppin-installer [command]");
    println!();
    println!("Commands:");
    println!("  install      Start the installation wizard");
    println!("  wizard       Start the installation wizard (alias)");
    println!("  version      Show version information");
    println!("  help         Show this help message");
    println!();
    println!("The installation wizard guides you through:");
    println!("  1. Language selection");
    println!("  2. Keyboard layout");
    println!("  3. Disk partitioning");
    println!("  4. User setup (username, hostname, password)");
    println!("  5. Bootloader configuration");
    println!("  6. Installation confirmation");
    println!("  7. System installation and first boot");
}