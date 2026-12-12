//! pcdiag: diagnóstico rápido de computadores para assistência técnica.

mod analise;
mod coleta;
mod modelo;
mod saida;

use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Copy, Clone, Debug, ValueEnum)]
enum Formato {
    Texto,
    Markdown,
    Json,
}

/// Gera um relatório de diagnóstico do computador (hardware, uso e alertas).
///
/// Código de saída: 0 = tudo certo, 1 = pontos de atenção, 2 = problema crítico,
/// 3 = erro ao ler o sistema.
#[derive(Parser, Debug)]
#[command(name = "pcdiag", version, about, long_about)]
struct Args {
    /// Formato do relatório
    #[arg(short, long, value_enum, default_value_t = Formato::Texto)]
    formato: Formato,

    /// Salva o relatório neste arquivo em vez de mostrar na tela
    #[arg(short, long)]
    saida: Option<PathBuf>,

    /// Número da ordem de serviço, impresso no cabeçalho
    #[arg(long = "os")]
    ordem_servico: Option<String>,

    /// Nome do cliente, impresso no cabeçalho
    #[arg(long)]
    cliente: Option<String>,

    /// Quantos processos listar (os que mais usam memória)
    #[arg(long, default_value_t = 5)]
    top: usize,

    /// Temperatura (°C) a partir da qual o relatório avisa
    #[arg(long, default_value_t = 80.0)]
    temp_atencao: f32,

    /// Uso de disco (%) a partir do qual o relatório avisa
    #[arg(long, default_value_t = 85.0)]
    disco_atencao: f32,
}

fn main() -> ExitCode {
    let args = Args::parse();

    let relatorio = match coleta::coletar(&coleta::Opcoes {
        top_processos: args.top,
        ordem_servico: args.ordem_servico.clone(),
        cliente: args.cliente.clone(),
    }) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("pcdiag: não foi possível ler o sistema: {e}");
            return ExitCode::from(3);
        }
    };

    let limites = analise::Limites {
        temp_atencao: args.temp_atencao,
        disco_atencao: args.disco_atencao,
        ..analise::Limites::default()
    };
    let alertas = analise::analisar(&relatorio, &limites);

    let conteudo = match args.formato {
        Formato::Texto => saida::texto(&relatorio, &alertas),
        Formato::Markdown => saida::markdown(&relatorio, &alertas),
        Formato::Json => saida::json(&relatorio, &alertas),
    };

    match &args.saida {
        Some(caminho) => {
            if let Err(e) = std::fs::write(caminho, &conteudo) {
                eprintln!("pcdiag: não foi possível salvar {}: {e}", caminho.display());
                return ExitCode::from(3);
            }
            eprintln!("Relatório salvo em {}", caminho.display());
        }
        None => print!("{conteudo}"),
    }

    ExitCode::from(analise::codigo_saida(&alertas) as u8)
}
