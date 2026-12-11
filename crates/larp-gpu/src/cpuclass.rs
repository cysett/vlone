//! VLONE-001: detecção da contagem de processadores lógicos da classe mais rápida (P-cores)
//! em CPUs híbridas (ex.: Intel Core i5-14400F com 6 P-cores / 12 threads + 4 E-cores).

use std::sync::OnceLock;

/// Retorna o total de processadores lógicos da classe de eficiência mais alta quando
/// há mais de uma classe de eficiência na CPU; retorna `None` em CPUs homogêneas.
pub fn fast_class_logical(cores: &[(u8, u64)]) -> Option<usize> {
    let min_class = cores.iter().map(|c| c.0).min()?;
    let max_class = cores.iter().map(|c| c.0).max()?;
    if min_class == max_class {
        return None;
    }
    let fast_mask = cores
        .iter()
        .filter(|c| c.0 == max_class)
        .fold(0u64, |acc, c| acc | c.1);
    let count = fast_mask.count_ones() as usize;
    (count > 0).then_some(count)
}

fn query_classed_cores() -> Option<Vec<(u8, u64)>> {
    use windows_sys::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, RelationProcessorCore,
    };

    const ENTRY_MIN: usize = 48;
    let mut len: u32 = 0;
    // SAFETY: primeira chamada com buffer nulo apenas para obter o tamanho necessário.
    unsafe {
        GetLogicalProcessorInformationEx(RelationProcessorCore, std::ptr::null_mut(), &mut len);
    }
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    // SAFETY: `buf` tem exatamente `len` bytes graváveis.
    let ok = unsafe {
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if ok == 0 {
        return None;
    }

    let data = &buf[..len as usize];
    let mut off = 0usize;
    let mut found = Vec::new();
    while off + 8 <= data.len() {
        let size = u32::from_le_bytes(data[off + 4..off + 8].try_into().ok()?) as usize;
        if size < ENTRY_MIN || off + size > data.len() {
            return None;
        }
        let entry = &data[off..off + size];
        let group_count = u16::from_le_bytes(entry[30..32].try_into().ok()?);
        let group_num = u16::from_le_bytes(entry[40..42].try_into().ok()?);
        if group_count != 1 || group_num != 0 {
            return None;
        }
        let eff_class = entry[9];
        let mask = u64::from_le_bytes(entry[32..40].try_into().ok()?);
        found.push((eff_class, mask));
        off += size;
    }
    Some(found)
}

/// Processadores lógicos efetivos para trabalho de frame:
/// 1. `LARP_FRAME_LOGICAL` (se válido, clamp 1..=256);
/// 2. `available_parallelism` se `LARP_CORES` for `free` ou `title`;
/// 3. P-cores (classe mais rápida) em CPUs híbridas, ou `available_parallelism` em fallback.
pub fn frame_logical() -> usize {
    static FRAME_LOGICAL: OnceLock<usize> = OnceLock::new();
    *FRAME_LOGICAL.get_or_init(|| {
        let total = std::thread::available_parallelism().map_or(8, |n| n.get());

        if let Ok(raw) = std::env::var("LARP_FRAME_LOGICAL")
            && let Ok(v) = raw.trim().parse::<usize>()
        {
            let clamped = v.clamp(1, 256);
            tracing::info!(
                total,
                frame_logical = clamped,
                "VLONE: processadores lógicos para trabalho de frame"
            );
            return clamped;
        }

        if let Ok(cores_env) = std::env::var("LARP_CORES") {
            let s = cores_env.trim();
            if s.eq_ignore_ascii_case("free") || s.eq_ignore_ascii_case("title") {
                tracing::info!(
                    total,
                    frame_logical = total,
                    "VLONE: processadores lógicos para trabalho de frame"
                );
                return total;
            }
        }

        let detected = query_classed_cores()
            .and_then(|cores| fast_class_logical(&cores))
            .unwrap_or(total);

        tracing::info!(
            total,
            frame_logical = detected,
            "VLONE: processadores lógicos para trabalho de frame"
        );
        detected
    })
}

#[cfg(test)]
mod tests {
    use super::fast_class_logical;

    #[test]
    fn hybrid_14400f_returns_12_p_threads() {
        // 6 P-cores (classe 1, 2 threads cada) + 4 E-cores (classe 0, 1 thread cada)
        let cores = [
            (1, 0b0000_0000_0000_0011),
            (1, 0b0000_0000_0000_1100),
            (1, 0b0000_0000_0011_0000),
            (1, 0b0000_0000_1100_0000),
            (1, 0b0000_0011_0000_0000),
            (1, 0b0000_1100_0000_0000),
            (0, 0b0001_0000_0000_0000),
            (0, 0b0010_0000_0000_0000),
            (0, 0b0100_0000_0000_0000),
            (0, 0b1000_0000_0000_0000),
        ];
        assert_eq!(fast_class_logical(&cores), Some(12));
    }

    #[test]
    fn homogeneous_cpu_returns_none() {
        let cores = [
            (0, 0b0000_0011),
            (0, 0b0000_1100),
            (0, 0b0011_0000),
            (0, 0b1100_0000),
        ];
        assert_eq!(fast_class_logical(&cores), None);
    }
}
