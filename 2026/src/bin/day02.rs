// (DAY=02; ls ./src/bin/day$DAY.rs | entr -cs "RUSTFLAGS=\"-D warnings\" cargo test --bin day$DAY && cargo run --bin day$DAY -- input/day$DAY")

//  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
fn main() {
    let entrada = std::fs::read_to_string(
        std::env::args().nth(1).unwrap()
    ).unwrap();
    println!("Leitura:\n{:?}", entrada);

    println!("{}", resolver(&entrada));
}

fn resolver(entrada: &str) -> usize {
    // for each character in the input
    let mut i: usize = 0;
    let mut total: usize = 0;
    let linha = ['r', 'o', 'y', 'g', 'b', 'v'];
    for car in entrada.chars() {
        let mut conta: usize = 0;
        while linha[i] != car {
            // println!("linha: {}    entrada: {}", linha[i], car);
            i += 1;
            i = i % linha.len();
            conta += 1;
        }

        if conta == 0
        {
            conta = linha.len();
        }
        // println!("linha: {}    entrada: {}    FOUND {}", linha[i], car, conta);
        total += conta;
        // step +1
        //      for each character in the sequence
        //      compare the character with the input + new varible dist = 1
        //          if the same -> return dist
        //          if different -> dist + 1, continue


    }
    // print!("total: ");
    // println!("{}", total);
    // let _ = entrada;
    // todo!()
    return total;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemplo_obbvb() {
        assert_eq!(resolver("obbvb"), 16);
    }

    #[test]
    fn exemplo_roygbv() {
        assert_eq!(resolver("roygbv"), 11);
    }

    #[test]
    fn exemplo_vbgyor() {
        assert_eq!(resolver("vbgyor"), 30);
    }

    #[test]
    fn exemplo_vvvvvv() {
        assert_eq!(resolver("vvvvvv"), 35);
    }
}
