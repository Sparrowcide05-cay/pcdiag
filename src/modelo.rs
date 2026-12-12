//! Estruturas de dados do relatório. Não dependem do sistema operacional,
//! então podem ser montadas à mão nos testes.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Relatorio {
    pub ordem_servico: Option<String>,
    pub cliente: Option<String>,
    pub sistema: Sistema,
    pub cpu: Cpu,
    pub memoria: Memoria,
    pub discos: Vec<Disco>,
    pub gpus: Vec<Gpu>,
    pub temperaturas: Vec<Temperatura>,
    pub processos: Vec<Processo>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Sistema {
    pub nome: String,
    pub versao: String,
    pub kernel: String,
    pub hostname: String,
    pub arquitetura: String,
    pub tempo_ligado_seg: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Cpu {
    pub modelo: String,
    pub nucleos_fisicos: Option<usize>,
    pub threads: usize,
    pub frequencia_mhz: u64,
    pub uso_percentual: f32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Memoria {
    pub total_bytes: u64,
    pub usada_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_usada_bytes: u64,
}

impl Memoria {
    pub fn uso_percentual(&self) -> f32 {
        percentual(self.usada_bytes, self.total_bytes)
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Disco {
    pub nome: String,
    pub ponto_montagem: String,
    pub sistema_arquivos: String,
    pub tipo: String,
    pub removivel: bool,
    pub total_bytes: u64,
    pub livre_bytes: u64,
}

impl Disco {
    pub fn uso_percentual(&self) -> f32 {
        percentual(
            self.total_bytes.saturating_sub(self.livre_bytes),
            self.total_bytes,
        )
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Gpu {
    pub fabricante: Option<String>,
    pub modelo: Option<String>,
    pub memoria_total_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Temperatura {
    pub sensor: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Processo {
    pub nome: String,
    pub pid: u32,
    pub memoria_bytes: u64,
    pub cpu_percentual: f32,
}

pub fn percentual(parte: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (parte as f64 / total as f64 * 100.0) as f32
    }
}

/// Formata bytes em unidades binárias legíveis (KiB, MiB, GiB...).
pub fn bytes_legiveis(bytes: u64) -> String {
    const UNIDADES: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut valor = bytes as f64;
    let mut i = 0;
    while valor >= 1024.0 && i < UNIDADES.len() - 1 {
        valor /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{bytes} B")
    } else {
        format!("{valor:.1} {}", UNIDADES[i])
    }
}

/// Formata segundos como "2d 03h 15min".
pub fn duracao_legivel(segundos: u64) -> String {
    let dias = segundos / 86_400;
    let horas = (segundos % 86_400) / 3_600;
    let minutos = (segundos % 3_600) / 60;
    if dias > 0 {
        format!("{dias}d {horas:02}h {minutos:02}min")
    } else {
        format!("{horas}h {minutos:02}min")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bytes_em_unidades() {
        assert_eq!(bytes_legiveis(512), "512 B");
        assert_eq!(bytes_legiveis(1536), "1.5 KiB");
        assert_eq!(bytes_legiveis(24 * 1024 * 1024 * 1024), "24.0 GiB");
    }

    #[test]
    fn duracao() {
        assert_eq!(duracao_legivel(59), "0h 00min");
        assert_eq!(duracao_legivel(3_660), "1h 01min");
        assert_eq!(
            duracao_legivel(2 * 86_400 + 3 * 3_600 + 15 * 60),
            "2d 03h 15min"
        );
    }

    #[test]
    fn percentual_com_total_zero_nao_divide_por_zero() {
        assert_eq!(percentual(10, 0), 0.0);
        assert_eq!(percentual(1, 4), 25.0);
    }

    #[test]
    fn uso_de_disco() {
        let d = Disco {
            nome: "nvme0n1p2".into(),
            ponto_montagem: "/".into(),
            sistema_arquivos: "btrfs".into(),
            tipo: "SSD".into(),
            removivel: false,
            total_bytes: 1000,
            livre_bytes: 250,
        };
        assert_eq!(d.uso_percentual(), 75.0);
    }
}
