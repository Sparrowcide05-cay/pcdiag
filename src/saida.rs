//! Converte o relatório em texto para o terminal, Markdown ou JSON.

use crate::analise::Alerta;
use crate::modelo::{Relatorio, bytes_legiveis, duracao_legivel};
use serde::Serialize;
use std::fmt::Write;

#[derive(Serialize)]
struct RelatorioJson<'a> {
    #[serde(flatten)]
    relatorio: &'a Relatorio,
    alertas: &'a [Alerta],
}

pub fn json(r: &Relatorio, alertas: &[Alerta]) -> String {
    serde_json::to_string_pretty(&RelatorioJson {
        relatorio: r,
        alertas,
    })
    .expect("o relatório sempre pode ser serializado")
}

pub fn texto(r: &Relatorio, alertas: &[Alerta]) -> String {
    let mut s = String::new();
    let linha = "─".repeat(60);
    let _ = writeln!(s, "{linha}\n PCDIAG · relatório de diagnóstico\n{linha}");
    if let Some(os) = &r.ordem_servico {
        let _ = writeln!(s, " OS nº {os}");
    }
    if let Some(c) = &r.cliente {
        let _ = writeln!(s, " Cliente: {c}");
    }

    secao(&mut s, "Sistema");
    let _ = writeln!(
        s,
        " {} {} ({})",
        r.sistema.nome, r.sistema.versao, r.sistema.arquitetura
    );
    let _ = writeln!(
        s,
        " Máquina: {}   Ligado há: {}",
        r.sistema.hostname,
        duracao_legivel(r.sistema.tempo_ligado_seg)
    );

    secao(&mut s, "Processador");
    let nucleos = r
        .cpu
        .nucleos_fisicos
        .map(|n| format!("{n} núcleos / "))
        .unwrap_or_default();
    let _ = writeln!(s, " {}", r.cpu.modelo);
    let _ = writeln!(
        s,
        " {nucleos}{} threads · {} MHz · uso {:.0}%",
        r.cpu.threads, r.cpu.frequencia_mhz, r.cpu.uso_percentual
    );

    secao(&mut s, "Memória");
    let _ = writeln!(
        s,
        " RAM  {} / {}  {} {:.0}%",
        bytes_legiveis(r.memoria.usada_bytes),
        bytes_legiveis(r.memoria.total_bytes),
        barra(r.memoria.uso_percentual()),
        r.memoria.uso_percentual()
    );
    if r.memoria.swap_total_bytes > 0 {
        let _ = writeln!(
            s,
            " Swap {} / {}",
            bytes_legiveis(r.memoria.swap_usada_bytes),
            bytes_legiveis(r.memoria.swap_total_bytes)
        );
    }

    if !r.gpus.is_empty() {
        secao(&mut s, "Placa de vídeo");
        for g in &r.gpus {
            let nome = [g.fabricante.as_deref(), g.modelo.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            let vram = g
                .memoria_total_bytes
                .map(|b| format!(" · {}", bytes_legiveis(b)))
                .unwrap_or_default();
            let _ = writeln!(s, " {}{vram}", if nome.is_empty() { "GPU" } else { &nome });
        }
    }

    secao(&mut s, "Armazenamento");
    let largura = r
        .discos
        .iter()
        .map(|d| d.ponto_montagem.chars().count())
        .max()
        .unwrap_or(0)
        .clamp(4, 40);
    for d in r.discos.iter().filter(|d| d.total_bytes > 0) {
        let _ = writeln!(
            s,
            " {:<largura$} {:<4} {:>10} livres de {:>10}  {} {:.0}%",
            d.ponto_montagem,
            d.tipo,
            bytes_legiveis(d.livre_bytes),
            bytes_legiveis(d.total_bytes),
            barra(d.uso_percentual()),
            d.uso_percentual()
        );
    }

    if !r.temperaturas.is_empty() {
        secao(&mut s, "Temperaturas");
        for t in &r.temperaturas {
            let _ = writeln!(s, " {:<30} {:>5.1} °C", t.sensor, t.celsius);
        }
    }

    if !r.processos.is_empty() {
        secao(&mut s, "Processos que mais usam memória");
        for p in &r.processos {
            let _ = writeln!(
                s,
                " {:<28} {:>10}  CPU {:>5.1}%",
                p.nome,
                bytes_legiveis(p.memoria_bytes),
                p.cpu_percentual
            );
        }
    }

    secao(&mut s, "Diagnóstico");
    if alertas.is_empty() {
        let _ = writeln!(s, " ✔ Nenhum problema encontrado.");
    }
    for a in alertas {
        let _ = writeln!(
            s,
            " [{}] {}: {}",
            a.nivel.rotulo(),
            a.componente,
            a.mensagem
        );
    }
    s
}

pub fn markdown(r: &Relatorio, alertas: &[Alerta]) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# Relatório de diagnóstico\n");
    if let Some(os) = &r.ordem_servico {
        let _ = writeln!(s, "**OS nº:** {os}  ");
    }
    if let Some(c) = &r.cliente {
        let _ = writeln!(s, "**Cliente:** {c}  ");
    }
    let _ = writeln!(
        s,
        "**Máquina:** {} · {} {}\n",
        r.sistema.hostname, r.sistema.nome, r.sistema.versao
    );

    let _ = writeln!(s, "## Diagnóstico\n");
    if alertas.is_empty() {
        let _ = writeln!(s, "Nenhum problema encontrado.\n");
    } else {
        let _ = writeln!(s, "| Nível | Componente | Observação |\n|---|---|---|");
        for a in alertas {
            let _ = writeln!(
                s,
                "| {} | {} | {} |",
                a.nivel.rotulo(),
                a.componente,
                a.mensagem
            );
        }
        let _ = writeln!(s);
    }

    let _ = writeln!(s, "## Hardware\n");
    let _ = writeln!(s, "| Item | Detalhe |\n|---|---|");
    let _ = writeln!(
        s,
        "| Processador | {} ({} threads) |",
        r.cpu.modelo, r.cpu.threads
    );
    let _ = writeln!(
        s,
        "| Memória | {} de {} ({:.0}%) |",
        bytes_legiveis(r.memoria.usada_bytes),
        bytes_legiveis(r.memoria.total_bytes),
        r.memoria.uso_percentual()
    );
    for g in &r.gpus {
        let _ = writeln!(
            s,
            "| Placa de vídeo | {} |",
            g.modelo.as_deref().unwrap_or("GPU")
        );
    }
    for d in r.discos.iter().filter(|d| d.total_bytes > 0) {
        let _ = writeln!(
            s,
            "| Disco {} | {} {}, {:.0}% em uso |",
            d.ponto_montagem,
            d.tipo,
            bytes_legiveis(d.total_bytes),
            d.uso_percentual()
        );
    }
    s
}

fn secao(s: &mut String, titulo: &str) {
    let _ = writeln!(s, "\n▌ {titulo}");
}

/// Barra de 20 caracteres, ex.: [██████░░░░░░░░░░░░░░]
pub fn barra(percentual: f32) -> String {
    let cheios = ((percentual.clamp(0.0, 100.0) / 100.0) * 20.0).round() as usize;
    format!("[{}{}]", "█".repeat(cheios), "░".repeat(20 - cheios))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::analise::{Limites, analisar, testes::relatorio_exemplo};

    #[test]
    fn barra_tem_tamanho_fixo() {
        assert_eq!(barra(0.0), format!("[{}]", "░".repeat(20)));
        assert_eq!(barra(50.0).chars().filter(|c| *c == '█').count(), 10);
        assert_eq!(barra(150.0), format!("[{}]", "█".repeat(20)));
    }

    #[test]
    fn texto_contem_os_e_cliente() {
        let r = relatorio_exemplo();
        let t = texto(&r, &[]);
        assert!(t.contains("OS nº 1234"));
        assert!(t.contains("Cliente: Maria"));
        assert!(t.contains("AMD Ryzen 7 5700G"));
        assert!(t.contains("Nenhum problema"));
    }

    #[test]
    fn json_valido_com_alertas() {
        let mut r = relatorio_exemplo();
        r.temperaturas[0].celsius = 95.0;
        let alertas = analisar(&r, &Limites::default());
        let v: serde_json::Value = serde_json::from_str(&json(&r, &alertas)).unwrap();
        assert_eq!(v["ordem_servico"], "1234");
        assert_eq!(v["alertas"][0]["nivel"], "critico");
    }

    #[test]
    fn markdown_tem_tabela_de_diagnostico() {
        let mut r = relatorio_exemplo();
        r.discos[0].livre_bytes = 1;
        let alertas = analisar(&r, &Limites::default());
        let md = markdown(&r, &alertas);
        assert!(md.starts_with("# Relatório de diagnóstico"));
        assert!(md.contains("| CRÍTICO | Disco C:\\ |"));
    }
}
