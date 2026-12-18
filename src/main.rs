use std::env;

const VERSION: &str = "1.0.0";
const NAME: &str = "lang-rust";

fn fib(n: usize) -> Vec<u64> {
    let count = n.min(50);
    let mut out = Vec::with_capacity(count);
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..count {
        out.push(a);
        let next = a + b;
        a = b;
        b = next;
    }
    out
}

fn primes(raw_limit: usize) -> Vec<usize> {
    let limit = raw_limit.clamp(2, 200);
    let mut sieve = vec![true; limit + 1];
    sieve[0] = false;
    sieve[1] = false;
    let mut p = 2;
    while p * p <= limit {
        if sieve[p] {
            let mut m = p * p;
            while m <= limit {
                sieve[m] = false;
                m += p;
            }
        }
        p += 1;
    }
    (2..=limit).filter(|&i| sieve[i]).collect()
}

fn parse_or(value: &str, fallback: usize) -> usize {
    value.parse().unwrap_or(fallback)
}

fn print_values<T: std::fmt::Display>(values: &[T]) {
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{value}");
    }
    println!();
}

fn usage() {
    println!("Sunset Polyglot - Rust CLI v{VERSION}");
    println!("Usage: cargo run -- <command> [arg]");
    println!("Commands:");
    println!("  hello [name]    Greet someone");
    println!("  fib [n]         First n Fibonacci numbers (default 10)");
    println!("  primes [limit]  Primes up to limit (default 30)");
    println!("  version         Show CLI version");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");
    let arg = args.get(2).map(String::as_str).unwrap_or("");

    match cmd {
        "hello" => {
            let who = if arg.is_empty() { "world" } else { arg };
            println!("Hello, {who}! Welcome to Rust x Sunset Polyglot.");
        }
        "fib" => print_values(&fib(parse_or(arg, 10))),
        "primes" => print_values(&primes(parse_or(arg, 30))),
        "version" => println!("{NAME} v{VERSION} - sunsetcomp"),
        _ => usage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fib_and_primes_work() {
        assert_eq!(fib(10), vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
        assert_eq!(primes(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert_eq!(fib(100).len(), 50);
        assert_eq!(primes(1), vec![2]);
    }
}
