// (DAY=01; ls ./src/bin/day$DAY.rs | entr -cs "RUSTFLAGS=\"-D warnings\" cargo run --bin day$DAY -- input/day$DAY.example && cargo run --bin day$DAY -- input/day$DAY")

fn main() {
    let entrada = std::fs::read_to_string(
        std::env::args().nth(1).unwrap()
    ).unwrap();
    // let mut vec_nbr = Vec::new();

    let mut tabela: std::collections::HashMap<i32, i32>
        = std::collections::HashMap::new();

    for linha in entrada.lines() {
        *tabela.entry(linha.parse::<i32>().unwrap())
            .or_insert(0) += 1;
        // vec_nbr.push(linha.parse::<i32>().unwrap());

    }
    // println!("Leitura\n{:?}", vec_nbr);
    // println!("Leitura\n{:?}", tabela);

    // Just learning to sort, please iognore this chunk
    // vec_nbr.sort_unstable();
    // vec_nbr.reverse();
    // println!("\nOrdenado:\n{:?}", vec_nbr);

    let mut pares: Vec<(i32, i32)> = tabela.into_iter().collect();
    pares.sort_by_key(|&(_chave, valor)| valor);
    pares.reverse();
    // println!("\nOrdenado:\n{:?}", pares);

    // print!("\n{} x {} x {} = ",
    //     pares[0].0,
    //     pares[1].0,
    //     pares[2].0
    // );
        println!("{}",
        pares[0].0 * pares[1].0 * pares[2].0
    );

// /////////////////////////////////////////////////////////////// HALF POINT //

    pares.reverse();
    //     print!("\n{} x {} x {} = ",
    //     pares[0].0,
    //     pares[1].0,
    //     pares[2].0
    // );
        println!("{}",
        pares[0].0 * pares[1].0 * pares[2].0
    );
}
