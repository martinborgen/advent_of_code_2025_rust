// You thank the cephalopods for the help and exit the trash compactor, finding yourself in the familiar halls of a North Pole research wing.

// Based on the large sign that says "teleporter hub", they seem to be researching teleportation; you can't help but try it for yourself and step onto the large yellow teleporter pad.

// Suddenly, you find yourself in an unfamiliar room! The room has no doors; the only way out is the teleporter. Unfortunately, the teleporter seems to be leaking magic smoke.

// Since this is a teleporter lab, there are lots of spare parts, manuals, and diagnostic equipment lying around. After connecting one of the diagnostic tools, it helpfully displays error code 0H-N0, which apparently means that there's an issue with one of the tachyon manifolds.

// You quickly locate a diagram of the tachyon manifold (your puzzle input). A tachyon beam enters the manifold at the location marked S; tachyon beams always move downward. Tachyon beams pass freely through empty space (.). However, if a tachyon beam encounters a splitter (^), the beam is stopped; instead, a new tachyon beam continues from the immediate left and from the immediate right of the splitter.

fn main() {
    let sample_input = lib::read_to_2d_char_vec("data/sample_input");
    println!("{:?}", sample_input);
}

fn count_splts_part_1(input: Vec<Vec<char>>, verbose: bool) -> u32 {
    let mut splits = 0;

    let rows = input.len();
    let start = input[0]
        .iter()
        .position(|a| *a == 'S')
        .expect("Error could not find start");

    let mut row = 1;
    let mut beams: Vec<usize> = Vec::new();
    beams.push(start);

    while row < rows {
        let splitters: Vec<usize> = input[row]
            .iter()
            .enumerate()
            .filter(|x| *x.1 == '^')
            .map(|x| x.0)
            .collect();

        let matches: Vec<usize> = beams
            .iter()
            .filter(|x| splitters.contains(x))
            .map(|x| *x)
            .collect();

        beams.retain(|x| !matches.contains(x));

        for i in matches {
            splits += 1;

            // NOTE: This should probably check for out of index.
            beams.push(i - 1);
            beams.push(i + 1);
        }

        if verbose {
            let mut line = input[row].clone();
            for beam in &beams {
                line[*beam] = '|';
            }

            for c in line {
                print!("{}", c);
            }
            println!();
        }

        row += 1;
    }

    splits
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_sample_input() {
        let sample_input = lib::read_to_2d_char_vec("data/sample_input");

        let res = count_splts_part_1(sample_input, true);
        assert_eq!(res, 21);
    }
}
