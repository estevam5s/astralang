use astrac::compile;
use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;
use std::path::PathBuf;

mod docgen;
mod formatter;
use formatter::{formatar, verificar};
use docgen::gerar_docs_projeto;

#[derive(Parser)]
#[command(name = "astrac")]
#[command(about = "Compilador da linguagem AstraLang", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, default_value = "false")]
    verbose: bool,

    #[arg(short, long, default_value = "false")]
    quiet: bool,
}

#[derive(Subcommand)]
enum Commands {
    New {
        #[arg(default_value = "app")]
        tipo: String,
        nome: String,
    },
    Build {
        arquivo: Option<PathBuf>,
        #[arg(long)]
        lib: bool,
        #[arg(long)]
        shared: bool,
        #[arg(short, long, default_value = "2")]
        opt_level: u8,
        #[arg(long)]
        target: Option<String>,
    },
    Run {
        arquivo: Option<PathBuf>,
        args: Vec<String>,
    },
    Test {
        #[arg(long)]
        coverage: bool,
        filtro: Option<String>,
    },
    Fmt {
        arquivos: Vec<PathBuf>,
        #[arg(long)]
        check: bool,
    },
    Doc {
        #[arg(long)]
        open: bool,
    },
    Lsp,
}

fn main() {
    let cli = Cli::parse();

    if cli.quiet {
        // Suprime logs
    } else if cli.verbose {
        println!("Modo verbose ativado");
    }

    match cli.command {
        Commands::New { tipo, nome } => {
            criar_projeto(&tipo, &nome);
        }
        Commands::Build {
            arquivo,
            lib,
            shared,
            opt_level,
            target: _target,
        } => {
            compilar_projeto(arquivo, lib, shared, opt_level);
        }
        Commands::Run { arquivo, args } => {
            executar_programa(arquivo, args);
        }
        Commands::Test { coverage, filtro } => {
            executar_testes(coverage, filtro);
        }
        Commands::Fmt { arquivos, check } => {
            formatar_codigo(arquivos, check);
        }
        Commands::Doc { open: _open } => {
            gerar_documentacao();
        }
        Commands::Lsp => {
            iniciar_lsp();
        }
    }
}

fn criar_projeto(tipo: &str, nome: &str) {
    println!("Criando novo projeto '{}' do tipo {}", nome, tipo);

    let dir = Path::new(nome);
    if dir.exists() {
        eprintln!("Erro: Diretório '{}' já existe", nome);
        std::process::exit(1);
    }

    fs::create_dir_all(dir).expect("Falha ao criar diretório");
    fs::create_dir_all(dir.join("src")).expect("Falha ao criar src");

    let main_content = r#"fn main() {
    println("Olá, AstraLang!");
}
"#;

    fs::write(dir.join("src/main.astra"), main_content).expect("Falha ao criar arquivo main.astra");

    let toml_content = format!(
        r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
"#,
        nome
    );

    fs::write(dir.join("astralang.toml"), toml_content).expect("Falha ao criar astralang.toml");

    println!("Projeto '{}' criado com sucesso!", nome);
    println!("Execute: cd {} && astrac run", nome);
}

fn compilar_projeto(arquivo: Option<PathBuf>, lib: bool, shared: bool, opt_level: u8) {
    let arquivo = arquivo.expect("Arquivo não especificado. Use: astrac build <arquivo.astra>");

    if !arquivo.exists() {
        eprintln!("Erro: Arquivo '{}' não encontrado", arquivo.display());
        std::process::exit(1);
    }

    println!("Compilando '{}'...", arquivo.display());
    println!("  Otimização: O{}", opt_level);
    println!(
        "  Biblioteca: {}",
        if lib { "sim (estática)" } else { "não" }
    );
    println!("  Compartilhada: {}", if shared { "sim" } else { "não" });

    let source = fs::read_to_string(&arquivo).expect("Falha ao ler arquivo");

    // Usar o compilador
    let output_path = arquivo.with_extension("ll");

    match compile(&source, &output_path) {
        result => {
            if result.success {
                println!("Sucesso! IR gerado em: {}", output_path.display());

                // Tentar compilar com llc se disponível
                compilar_llvm_ir(&output_path, lib, shared);
            } else {
                eprintln!("Erros durante compilação:");
                for erro in &result.errors {
                    eprintln!("  {}:{} - {}", erro.line, erro.column, erro.message);
                }
                std::process::exit(1);
            }
        }
    }
}

fn compilar_llvm_ir(ir_path: &Path, _lib: bool, _shared: bool) {
    // Tentar usar llc se disponível
    let output_exe = ir_path.with_extension("");

    println!("Tentando compilar IR para executável...");

    // Verifica se llc está disponível
    let result = std::process::Command::new("llc").arg("--version").output();

    match result {
        Ok(output) => {
            if output.status.success() {
                // Compila com llc
                let compile_result = std::process::Command::new("llc")
                    .arg("-O3")
                    .arg(ir_path)
                    .arg("-o")
                    .arg(&output_exe.with_extension("s"))
                    .output();

                if compile_result.is_ok() {
                    println!("Assembly gerado!");
                }
            } else {
                println!("LLVM não disponível. IR salvo em: {}", ir_path.display());
                println!(
                    "Para compilar manualmente, instale LLVM e use: llc -O3 {}",
                    ir_path.display()
                );
            }
        }
        Err(_) => {
            println!("LLVM não disponível. IR salvo em: {}", ir_path.display());
            println!(
                "Para compilar manualmente, instale LLVM e use: llc -O3 {}",
                ir_path.display()
            );
        }
    }
}

fn executar_programa(arquivo: Option<PathBuf>, args: Vec<String>) {
    let arquivo = arquivo.expect("Arquivo não especificado. Use: astrac run <arquivo.astra>");

    println!("Executando '{}'...", arquivo.display());
    println!("Args: {:?}", args);

    // Primeiro compila
    compilar_projeto(Some(arquivo.clone()), false, false, 2);

    // Depois tenta executar
    let ir_path = arquivo.with_extension("ll");
    if ir_path.exists() {
        println!("Execute o IR com: lli {}", ir_path.display());
    }
}

fn executar_testes(coverage: bool, filtro: Option<String>) {
    println!("Executando testes...");
    println!("Coverage: {}", coverage);
    println!("Filtro: {:?}", filtro);

    // Por agora, apenas mostra mensagem
    println!("Frame de testes ainda não implementado");
}

fn formatar_codigo(arquivos: Vec<PathBuf>, check: bool) {
    let arquivos: Vec<PathBuf> = if arquivos.is_empty() {
        // Buscar todos os arquivos .astra
        std::env::current_dir().map(|p| vec![p]).unwrap_or_default()
    } else {
        arquivos
    };

    for arquivo in &arquivos {
        if arquivo.extension().map_or(false, |ext| ext == "astra") {
            println!("Processando '{}'...", arquivo.display());

            match verificar(arquivo) {
                Ok(precisa_formatar) => {
                    if check {
                        if precisa_formatar {
                            println!("  Precisa formatação: {}", arquivo.display());
                        } else {
                            println!("  Ok: {}", arquivo.display());
                        }
                    } else if precisa_formatar {
                        match formatar(arquivo) {
                            Ok(conteudo) => {
                                if let Err(e) = fs::write(arquivo, &conteudo) {
                                    eprintln!("  Erro ao escrever: {}", e);
                                } else {
                                    println!("  Formatado: {}", arquivo.display());
                                }
                            }
                            Err(e) => {
                                eprintln!("  Erro: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("  Erro: {}", e);
                }
            }
        }
    }
}

fn gerar_documentacao() {
    println!("Gerando documentação...");
    
    let dir = std::env::current_dir()
        .expect("Erro ao obter diretório atual");
    
    match gerar_docs_projeto(&dir) {
        Ok(doc) => {
            let output = dir.join("docs.md");
            if let Err(e) = fs::write(&output, &doc) {
                eprintln!("Erro ao escrever documentação: {}", e);
            } else {
                println!("Documentação gerada em: {}", output.display());
            }
        }
        Err(e) => {
            eprintln!("Erro: {}", e);
        }
    }
}

fn iniciar_lsp() {
    println!("Iniciando servidor LSP...");
    println!("LSP ainda não implementado");
}
