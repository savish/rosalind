use anyhow::Context;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "rosalind",
    version,
    about = "Solutions to the Rosalind Project problem set"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Counting DNA Nucleotides
    Dna { dna_string: String },
    /// Transcribing DNA into RNA
    Rna { dna_string: String },
    /// Complementing a Strand of DNA
    Revc { dna_string: String },
    /// Translating RNA into Protein
    Prot { rna_file: PathBuf },
    /// Computing GC Content
    Gc { dna_file: PathBuf },
    /// Rabbits and Recurrence Relations
    Fib {
        /// Number of months
        #[arg(short = 'm', long)]
        months: u8,
        /// Rabbit pairs per litter
        #[arg(short = 'p', long)]
        pairs: u8,
    },
    /// Mortal Fibonacci Rabbits
    Fibd {
        /// Number of months
        #[arg(short = 'm', long)]
        months: u8,
        /// Life expectancy of a rabbit pair
        #[arg(short = 'l', long)]
        life_expectancy: u8,
    },
    /// Counting Point Mutations
    Hamm { string_1: String, string_2: String },
    /// Enumerating Gene Orders
    Perm { permutation_length: u8 },
    /// Enumerating Oriented Gene Orderings
    Sign { permutation_length: u8 },
    /// Finding a Motif in DNA
    Subs {
        dna_string: String,
        substring: String,
    },
    /// Inferring mRNA from Protein
    Mrna { protein_string: String },
    /// Introduction to Mendelian Inheritance
    Iprb {
        homozygous_d: u32,
        heterozygous: u32,
        homozygous_r: u32,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Dna { dna_string } => runners::dna(&dna_string),
        Commands::Rna { dna_string } => runners::rna(&dna_string),
        Commands::Revc { dna_string } => runners::revc(&dna_string),
        Commands::Prot { rna_file } => runners::prot(&rna_file),
        Commands::Gc { dna_file } => runners::gc(&dna_file),
        Commands::Fib { months, pairs } => runners::fib(months, pairs),
        Commands::Fibd {
            months,
            life_expectancy,
        } => runners::fibd(months, life_expectancy),
        Commands::Hamm { string_1, string_2 } => runners::hamm(&string_1, &string_2),
        Commands::Perm { permutation_length } => runners::perm(permutation_length),
        Commands::Sign { permutation_length } => runners::sign(permutation_length),
        Commands::Subs {
            dna_string,
            substring,
        } => runners::subs(&dna_string, &substring),
        Commands::Mrna { protein_string } => runners::mrna(&protein_string),
        Commands::Iprb {
            homozygous_d,
            heterozygous,
            homozygous_r,
        } => runners::iprb(homozygous_d, heterozygous, homozygous_r),
    }
}

mod runners {
    use super::*;
    use rosalind::fib::*;
    use rosalind::gen_str::*;
    use rosalind::gene::*;
    use rosalind::perm::*;
    use std::fs;
    use std::path::Path;

    fn fdna_from_string(fdna: &str) -> FASTA {
        let mut lines = fdna.split_whitespace();
        let label = lines.next().unwrap_or_default();
        let dna_string = lines.collect::<Vec<&str>>().join("");

        FASTA::new(DNA::new(&dna_string), label)
    }

    pub fn dna(dna_string: &str) -> anyhow::Result<()> {
        let dna = DNA::new(dna_string);
        let counts = dna.count_symbols();
        println!("{} {} {} {}", counts[0], counts[1], counts[2], counts[3]);
        Ok(())
    }

    pub fn rna(dna_string: &str) -> anyhow::Result<()> {
        println!("{}", RNA::from(DNA::new(dna_string)));
        Ok(())
    }

    pub fn revc(dna_string: &str) -> anyhow::Result<()> {
        println!("{}", DNA::new(dna_string).reverse_complement());
        Ok(())
    }

    pub fn prot(rna_file_name: &Path) -> anyhow::Result<()> {
        let rna_string = fs::read_to_string(rna_file_name)
            .with_context(|| format!("reading {rna_file_name:?}"))?;
        println!("{}", Protein::from(RNA::new(&rna_string)));
        Ok(())
    }

    pub fn gc(dna_file_name: &Path) -> anyhow::Result<()> {
        let fasta_dna_strings = fs::read_to_string(dna_file_name)
            .with_context(|| format!("reading {dna_file_name:?}"))?;

        let fdna_array: Vec<FASTA> = fasta_dna_strings
            .split('>')
            .filter(|fdna| !fdna.is_empty())
            .map(fdna_from_string)
            .collect();

        for fdna in &fdna_array {
            println!("{}", fdna.label());
            println!("{}", fdna.gc_content());
        }
        Ok(())
    }

    pub fn fib(months: u8, pairs: u8) -> anyhow::Result<()> {
        let month_idx = months.checked_sub(1).context("months must be > 0")? as usize;
        let result = population(pairs as usize)
            .nth(month_idx)
            .context("invalid month index")?;
        println!("{result}\n");
        Ok(())
    }

    pub fn fibd(months: u8, life_expectancy: u8) -> anyhow::Result<()> {
        let month_idx = months.checked_sub(1).context("months must be > 0")? as usize;
        let result = population_with_moratilty(1, life_expectancy as usize)
            .nth(month_idx)
            .context("invalid month index")?;
        println!("{result}\n");
        Ok(())
    }

    pub fn hamm(string_1: &str, string_2: &str) -> anyhow::Result<()> {
        println!("{}", rosalind::hamming_distance(string_1, string_2));
        Ok(())
    }

    pub fn perm(permutation_length: u8) -> anyhow::Result<()> {
        println!("{}", factorial(u64::from(permutation_length)));
        for code in permutations((1i64..=i64::from(permutation_length)).collect::<Vec<_>>()) {
            println!("{code}");
        }
        Ok(())
    }

    pub fn sign(permutation_length: u8) -> anyhow::Result<()> {
        let permutation_length_pow2 = 2u64.pow(u32::from(permutation_length));

        println!(
            "{}",
            factorial(u64::from(permutation_length)) * permutation_length_pow2
        );

        for code in permutations((1i64..=i64::from(permutation_length)).collect::<Vec<_>>()) {
            let vec = &*code; // Deref from wrapper
            for binary in 0..permutation_length_pow2 {
                let binary = generate_binary(binary, permutation_length as usize);
                let perm = binary
                    .iter()
                    .zip(vec.iter())
                    .map(|(sign, val)| *sign * *val)
                    .collect::<Vec<_>>();
                println!("{}", VecWrapper::new(perm));
            }
        }
        Ok(())
    }

    pub fn subs(dna_string: &str, substring: &str) -> anyhow::Result<()> {
        println!(
            "{}",
            rosalind::substring_locations(dna_string, substring)
                .iter()
                .map(|x| (x + 1).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        );
        Ok(())
    }

    pub fn mrna(protein_string: &str) -> anyhow::Result<()> {
        println!("{}", Protein::new(protein_string).rna_count_mod(1_000_000));
        Ok(())
    }

    pub fn iprb(homozygous_d: u32, heterozygous: u32, homozygous_r: u32) -> anyhow::Result<()> {
        let population = rosalind::gene::Population::new(homozygous_d, heterozygous, homozygous_r);

        let parents = Organism::parents();

        let result = parents
            .iter()
            .map(|&(p1, p2)| p1.has_dominant_child(p2) * population.select_parents(p1, p2))
            .sum::<f64>();

        println!("{result}");
        Ok(())
    }
}
