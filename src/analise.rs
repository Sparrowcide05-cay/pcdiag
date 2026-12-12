//! Regras que transformam as leituras em alertas para o técnico.

use crate::modelo::{Relatorio, bytes_legiveis};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Nivel {
    Info,
    Atencao,
    Critico,
}

impl Nivel {
    pub fn rotulo(self) -> &'static str {
        match self {
            Nivel::Info => "INFO",
            Nivel::Atencao => "ATENÇÃO",
            Nivel::Critico => "CRÍTICO",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alerta {
    pub nivel: Nivel,
    pub componente: String,
    pub mensagem: String,
}

/// Limites usados na análise. Podem ser ajustados pela linha de comando.
#[derive(Debug, Clone, Copy)]
pub struct Limites {
    pub disco_atencao: f32,
    pub disco_critico: f32,
    pub ram_atencao: f32,
    pub temp_atencao: f32,
    pub temp_critico: f32,
    pub ram_minima_gib: f32,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            disco_atencao: 85.0,
            disco_critico: 95.0,
            ram_atencao: 85.0,
            temp_atencao: 80.0,
            temp_critico: 90.0,
            ram_minima_gib: 8.0,
        }
    }
}

const GIB: f32 = 1024.0 * 1024.0 * 1024.0;

pub fn analisar(r: &Relatorio, lim: &Limites) -> Vec<Alerta> {
    let mut alertas = Vec::new();
    let mut add = |nivel, componente: &str, mensagem: String| {
        alertas.push(Alerta {
            nivel,
            componente: componente.to_string(),
            mensagem,
        })
    };

    // Memória
    let uso_ram = r.memoria.uso_percentual();
    if uso_ram >= lim.ram_atencao {
        add(
            Nivel::Atencao,
            "Memória",
            format!("RAM em {uso_ram:.0}% de uso. Verifique processos em segundo plano."),
        );
    }
    let ram_gib = r.memoria.total_bytes as f32 / GIB;
    if r.memoria.total_bytes > 0 && ram_gib < lim.ram_minima_gib {
        add(
            Nivel::Info,
            "Memória",
            format!("Apenas {ram_gib:.1} GiB de RAM. Considere um upgrade."),
        );
    }
    if r.memoria.swap_total_bytes > 0 {
        let uso_swap =
            crate::modelo::percentual(r.memoria.swap_usada_bytes, r.memoria.swap_total_bytes);
        if uso_swap >= 50.0 {
            add(
                Nivel::Atencao,
                "Memória",
                format!("Swap em {uso_swap:.0}%: o sistema está sem RAM livre."),
            );
        }
    }

    // Discos (ignora pseudo-sistemas sem tamanho)
    for d in r.discos.iter().filter(|d| d.total_bytes > 0) {
        let uso = d.uso_percentual();
        let alvo = format!("Disco {}", d.ponto_montagem);
        let livre = bytes_legiveis(d.livre_bytes);
        if uso >= lim.disco_critico {
            add(
                Nivel::Critico,
                &alvo,
                format!("{uso:.0}% cheio (só {livre} livres). Libere espaço com urgência."),
            );
        } else if uso >= lim.disco_atencao {
            add(
                Nivel::Atencao,
                &alvo,
                format!("{uso:.0}% cheio ({livre} livres)."),
            );
        }
        if d.tipo == "HDD" && !d.removivel && d.ponto_montagem_e_sistema() {
            add(
                Nivel::Info,
                &alvo,
                "Sistema em HDD. Trocar por SSD deixa o PC bem mais rápido.".into(),
            );
        }
    }

    // Temperaturas
    for t in &r.temperaturas {
        if t.celsius >= lim.temp_critico {
            add(
                Nivel::Critico,
                &t.sensor,
                format!(
                    "{:.0} °C. Verifique cooler, pasta térmica e poeira.",
                    t.celsius
                ),
            );
        } else if t.celsius >= lim.temp_atencao {
            add(
                Nivel::Atencao,
                &t.sensor,
                format!("{:.0} °C, acima do ideal.", t.celsius),
            );
        }
    }

    // Tempo ligado
    if r.sistema.tempo_ligado_seg > 14 * 86_400 {
        add(
            Nivel::Info,
            "Sistema",
            "Ligado há mais de 14 dias sem reiniciar.".into(),
        );
    }

    alertas.sort_by_key(|a| std::cmp::Reverse(a.nivel));
    alertas
}

impl crate::modelo::Disco {
    /// Verdadeiro para a partição onde o sistema costuma estar.
    pub fn ponto_montagem_e_sistema(&self) -> bool {
        let p = self.ponto_montagem.to_ascii_uppercase();
        p == "/" || p == "C:\\" || p == "C:"
    }
}

/// Código de saída para scripts: 0 = ok, 1 = atenção, 2 = crítico.
pub fn codigo_saida(alertas: &[Alerta]) -> i32 {
    match alertas.iter().map(|a| a.nivel).max() {
        Some(Nivel::Critico) => 2,
        Some(Nivel::Atencao) => 1,
        _ => 0,
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::modelo::*;

    pub fn relatorio_exemplo() -> Relatorio {
        Relatorio {
            ordem_servico: Some("1234".into()),
            cliente: Some("Maria".into()),
            sistema: Sistema {
                nome: "Windows".into(),
                versao: "11 (26200)".into(),
                kernel: "26200".into(),
                hostname: "PC-MARIA".into(),
                arquitetura: "x86_64".into(),
                tempo_ligado_seg: 3_600,
            },
            cpu: Cpu {
                modelo: "AMD Ryzen 7 5700G".into(),
                nucleos_fisicos: Some(8),
                threads: 16,
                frequencia_mhz: 3800,
                uso_percentual: 12.5,
            },
            memoria: Memoria {
                total_bytes: 16 * 1024 * 1024 * 1024,
                usada_bytes: 6 * 1024 * 1024 * 1024,
                swap_total_bytes: 0,
                swap_usada_bytes: 0,
            },
            discos: vec![Disco {
                nome: "SSD".into(),
                ponto_montagem: "C:\\".into(),
                sistema_arquivos: "NTFS".into(),
                tipo: "SSD".into(),
                removivel: false,
                total_bytes: 500_000_000_000,
                livre_bytes: 200_000_000_000,
            }],
            gpus: vec![],
            temperaturas: vec![Temperatura {
                sensor: "CPU".into(),
                celsius: 55.0,
            }],
            processos: vec![Processo {
                nome: "chrome.exe".into(),
                pid: 42,
                memoria_bytes: 900 * 1024 * 1024,
                cpu_percentual: 3.0,
            }],
        }
    }

    #[test]
    fn pc_saudavel_nao_gera_alertas() {
        let a = analisar(&relatorio_exemplo(), &Limites::default());
        assert!(a.is_empty(), "{a:?}");
        assert_eq!(codigo_saida(&a), 0);
    }

    #[test]
    fn disco_quase_cheio_e_critico() {
        let mut r = relatorio_exemplo();
        r.discos[0].livre_bytes = 10_000_000_000; // 98% cheio
        let a = analisar(&r, &Limites::default());
        assert_eq!(a[0].nivel, Nivel::Critico);
        assert_eq!(a[0].componente, "Disco C:\\");
        assert_eq!(codigo_saida(&a), 2);
    }

    #[test]
    fn temperatura_alta_vira_atencao() {
        let mut r = relatorio_exemplo();
        r.temperaturas[0].celsius = 84.0;
        let a = analisar(&r, &Limites::default());
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].nivel, Nivel::Atencao);
        assert_eq!(codigo_saida(&a), 1);
    }

    #[test]
    fn sistema_em_hdd_sugere_ssd() {
        let mut r = relatorio_exemplo();
        r.discos[0].tipo = "HDD".into();
        let a = analisar(&r, &Limites::default());
        assert!(a.iter().any(|x| x.mensagem.contains("SSD")));
    }

    #[test]
    fn pouca_ram_e_ram_cheia() {
        let mut r = relatorio_exemplo();
        r.memoria.total_bytes = 4 * 1024 * 1024 * 1024;
        r.memoria.usada_bytes = r.memoria.total_bytes / 10 * 9;
        let a = analisar(&r, &Limites::default());
        assert_eq!(a.len(), 2);
        assert_eq!(
            a[0].nivel,
            Nivel::Atencao,
            "alertas mais graves vêm primeiro"
        );
    }

    #[test]
    fn limites_personalizados() {
        let mut r = relatorio_exemplo();
        r.temperaturas[0].celsius = 70.0;
        let lim = Limites {
            temp_atencao: 65.0,
            ..Limites::default()
        };
        assert_eq!(analisar(&r, &lim).len(), 1);
    }
}
