use std::io;
use std::thread;
use std::time::Duration;
fn main() {
    println!("Hello worlds");
    println!("Enter a name:");

    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    print!("You entered {}", guess);

    let x: u32 =  guess.trim().parse().expect("Please type a number!");
    iceramgay(x);
}

fn iceramgay(x: u32) {
    let mut i = 0;
    loop {
        if i > 1000
        {
            println!("ICERAMGAYLLAST");
            break;
        }
        println!("{}", x);
        i += 1;
    }
    thread::sleep(Duration::from_secs(30));
}