use sysinfo::{Components, System};

struct ProcessInfo {
    name: String,
    cpu_usage: f32,
    pid: String,
    memory: u64,
}

struct SystemInfo {
    os: Option<String>,
    hostname: Option<String>,
    kernel: Option<String>,
    free_memory: u64,
    cpu_usage: f32,
    top_process: Option<ProcessInfo>,
}


fn main() {
    let mut sys = System::new_all();

    loop {
        sys.refresh_all();

        let info = collect_info(&mut sys);

        display(&info);

        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}


fn collect_info(sys: &mut System) -> SystemInfo {
    let free_memory = sys.total_memory() - sys.used_memory();

    let cpu_usage = calculate_cpu(sys);


    let top_process = sys
        .processes()
        .iter()
        .max_by_key(|(_, process)| process.memory())
        .map(|(pid, process)| {
            ProcessInfo {
                name: process.name().to_string_lossy().to_string(),
                cpu_usage: process.cpu_usage(),
                pid: format!("{:?}", pid),
                memory: process.memory(),
            }
        });


    SystemInfo {
        os: System::name(),
        hostname: System::host_name(),
        kernel: System::kernel_version(),
        free_memory,
        cpu_usage,
        top_process,
    }
}


fn calculate_cpu(sys: &mut System) -> f32 {
    sys.refresh_cpu_usage();

    let mut sum = 0.0;

    for cpu in sys.cpus() {
        sum += cpu.cpu_usage();
    }

    sum / sys.cpus().len() as f32
}


fn display(info: &SystemInfo) {
    // очистка терминала
    print!("\x1B[2J\x1B[1;1H");


    println!("==========================");
    println!("      SYSTEM MONITOR");
    println!("==========================");


    println!();

    println!("OS: {:?}", info.os);
    println!("PC: {:?}", info.hostname);
    println!("Kernel: {:?}", info.kernel);

    println!();

    println!("CPU usage: {:.2}%", info.cpu_usage);

    println!(
        "Free memory: {} MB",
        info.free_memory / 1024 / 1024
    );


    println!();

    println!("TOP MEMORY PROCESS:");

    match &info.top_process {
        Some(process) => {
            println!("Name: {}", process.name);
            println!("PID: {}", process.pid);
            println!("CPU: {:.2}%", process.cpu_usage);
            println!(
                "Memory: {} MB",
                process.memory / 1024 / 1024
            );
        }

        None => {
            println!("No processes found");
        }
    }

    println!();
    println!("==========================");
}