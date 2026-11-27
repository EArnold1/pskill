use std::{
    env,
    io::{self, Result},
    process::Command,
};

fn sigterm(pids: &[i32]) -> Result<()> {
    // `-TERM` here specifying send `SIGTERM`(12)
    let status = Command::new("kill")
        .arg("-TERM")
        .args(pids.iter().map(i32::to_string))
        .status()?;

    if !status.success() {
        return Err(io::Error::other(format!(
            "kill exited with status: {status}"
        )));
    }

    Ok(())
}

// To kill a process associated with a port
// List all the processes associated with the port
// Send a SIGTERM signal to them

fn port_to_pid(port: u32) -> Result<Vec<i32>> {
    let output = Command::new("lsof")
        .args(["-t", &format!("-i:{port}")])
        .output()?;

    if !output.status.success() {
        return Err(io::Error::other(format!(
            "lsof exited with status: {}",
            output.status
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    let pids = stdout
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect();

    Ok(pids)
}

fn main() {
    let args = env::args().collect::<Vec<String>>();

    if args.len() < 2 {
        eprintln!("provide enough args");
        return;
    }

    let flag = &args[1];

    match flag.as_str() {
        "-p" => {
            let pids = &args[2..]
                .iter()
                .filter_map(|p| p.parse::<i32>().ok())
                .collect::<Vec<i32>>();

            if let Err(e) = sigterm(pids) {
                eprintln!("{:?}", e);
            }
        }
        "-i" => {
            if args.len() != 3 {
                eprintln!("provide exactly one port");
                return;
            }

            if let Ok(port) = &args[2].parse::<u32>() {
                match port_to_pid(*port) {
                    Ok(pids) => {
                        if let Err(e) = sigterm(&pids) {
                            eprintln!("{:?}", e);
                        }
                    }
                    Err(e) => eprintln!("{:?}", e),
                }
            } else {
                eprintln!("pass in a valid port")
            }
        }
        _ => eprintln!("pass a correct flag, -p or -i"),
    }
}
