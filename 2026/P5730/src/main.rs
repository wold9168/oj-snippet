use std::io;
struct Graph {
    mp: [[char; 3]; 5],
}
fn main() {
    let g: [Graph; 10] = [
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['X', '.', 'X'],
                ['X', '.', 'X'],
                ['X', '.', 'X'],
                ['X', 'X', 'X'],
            ],
        },
        Graph {
            mp: [
                ['.', '.', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['X', 'X', 'X'],
                ['X', '.', '.'],
                ['X', 'X', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['X', 'X', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', '.', 'X'],
                ['X', '.', 'X'],
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['X', '.', '.'],
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['X', 'X', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['X', '.', '.'],
                ['X', 'X', 'X'],
                ['X', '.', 'X'],
                ['X', 'X', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
                ['.', '.', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['X', '.', 'X'],
                ['X', 'X', 'X'],
                ['X', '.', 'X'],
                ['X', 'X', 'X'],
            ],
        },
        Graph {
            mp: [
                ['X', 'X', 'X'],
                ['X', '.', 'X'],
                ['X', 'X', 'X'],
                ['.', '.', 'X'],
                ['X', 'X', 'X'],
            ],
        },
    ];
    let mut digit = String::new();
    io::stdin().read_line(&mut digit).unwrap();
    let digit: usize = digit.trim().parse().unwrap();

    let mut number = String::new();
    io::stdin().read_line(&mut number).unwrap();
    let number = number.trim();

    let mut result: [Vec<char>; 5] = Default::default();
    for c in number.bytes() {
        let gra = &g[((c as u8) - ('0' as u8)) as usize].mp;
        for i in 0..5 {
            result[i].extend(gra[i]);
            result[i].push('.');
        }
    }
    for j in 0..5 {
        for i in 0..digit * 4 - 1 {
            print!("{}", result[j][i]);
        }
        print!("\n");
    }

    println!("");
}
