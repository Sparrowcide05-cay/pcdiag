//! Lê as informações reais da máquina com a crate `sysinfo`.

use crate::modelo::*;
use std::thread;
use sysinfo::{Components, DiskKind, Disks, Gpus, MINIMUM_CPU_UPDATE_INTERVAL, System};

pub struct Opcoes {
    pub top_processos: usize,
    pub ordem_servico: Option<String>,
    pub cliente: Option<String>,
}

pub fn coletar(op: &Opcoes) -> Result<Relatorio, sysinfo::Error> {
    let mut sys = System::new_all()?;
    // O uso de CPU é calculado entre duas leituras.
    thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL.max(std::time::Duration::from_millis(250)));
    sys.refresh_all();

    let sistema = Sistema {
        nome: System::name().unwrap_or_else(|_| "desconhecido".into()),
        versao: System::long_os_version()
            .or_else(|_| System::os_version())
            .unwrap_or_else(|_| "desconhecida".into()),
        kernel: System::kernel_version().unwrap_or_default(),
        hostname: System::host_name().unwrap_or_default(),
        arquitetura: System::cpu_arch(),
        tempo_ligado_seg: System::uptime().unwrap_or(0),
    };

    let cpus = sys.cpus();
    let cpu = Cpu {
        modelo: cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_default(),
        nucleos_fisicos: System::physical_core_count().ok(),
        threads: cpus.len(),
        frequencia_mhz: cpus.first().map(|c| c.frequency()).unwrap_or(0),
        uso_percentual: sys.global_cpu_usage(),
    };

    let memoria = Memoria {
        total_bytes: sys.total_memory(),
        usada_bytes: sys.used_memory(),
        swap_total_bytes: sys.total_swap(),
        swap_usada_bytes: sys.used_swap(),
    };

    let discos = Disks::new_with_refreshed_list()
        .map(|lista| {
            lista
                .iter()
                .map(|d| Disco {
                    nome: d.name().to_string_lossy().into_owned(),
                    ponto_montagem: d.mount_point().to_string_lossy().into_owned(),
                    sistema_arquivos: d.file_system().to_string_lossy().into_owned(),
                    tipo: match d.kind() {
                        DiskKind::SSD => "SSD".into(),
                        DiskKind::HDD => "HDD".into(),
                        _ => "?".into(),
                    },
                    removivel: d.is_removable(),
                    total_bytes: d.total_space(),
                    livre_bytes: d.available_space(),
                })
                .collect()
        })
        .unwrap_or_default();

    let gpus = Gpus::new_with_refreshed_list()
        .map(|lista| {
            lista
                .iter()
                .map(|g| Gpu {
                    fabricante: g.vendor().map(str::to_string),
                    modelo: g.model().map(str::to_string),
                    memoria_total_bytes: g.total_memory(),
                })
                .collect()
        })
        .unwrap_or_default();

    let temperaturas = Components::new_with_refreshed_list()
        .map(|lista| {
            lista
                .iter()
                .filter_map(|c| {
                    c.temperature()
                        .filter(|t| t.is_finite() && *t > 0.0)
                        .map(|celsius| Temperatura {
                            sensor: c.label().to_string(),
                            celsius,
                        })
                })
                .collect()
        })
        .unwrap_or_default();

    let mut processos: Vec<Processo> = sys
        .processes()
        .iter()
        // No Linux cada thread aparece como processo; fica só o processo principal.
        .filter(|(_, p)| p.thread_kind().is_none())
        .map(|(pid, p)| Processo {
            nome: p.name().to_string_lossy().into_owned(),
            pid: pid.as_u32(),
            memoria_bytes: p.memory(),
            cpu_percentual: p.cpu_usage(),
        })
        .collect();
    processos.sort_by_key(|p| std::cmp::Reverse(p.memoria_bytes));
    processos.truncate(op.top_processos);

    Ok(Relatorio {
        ordem_servico: op.ordem_servico.clone(),
        cliente: op.cliente.clone(),
        sistema,
        cpu,
        memoria,
        discos,
        gpus,
        temperaturas,
        processos,
    })
}
