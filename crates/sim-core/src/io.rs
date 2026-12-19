//! 引擎與磁碟 / CLI / 未來 3D 視覺化完全解耦之 I/O 抽象層。

use crate::records::CandidateRecord;

#[derive(Debug)]
pub enum IoError {
    Os(std::io::Error),
    InvalidHeader(&'static str),
    LengthMismatch { expected: usize, actual: usize },
}

impl From<std::io::Error> for IoError {
    fn from(err: std::io::Error) -> Self {
        Self::Os(err)
    }
}

/// 唯讀零拷貝 3D 準晶網格視圖（DOD SoA 切片，天然對接 .e8mesh 與未來 WebGL/WASM）
#[derive(Debug, Clone, Copy)]
pub struct MeshView<'a> {
    pub coords_par: &'a [[f64; 3]],
    pub coords_perp: &'a [[f64; 3]],
    pub window_weight: &'a [f64],
    pub star0: &'a [f64],
    pub edge_u: &'a [u32],
    pub edge_v: &'a [u32],
    pub star1: &'a [f64],
}

/// 大宗相圖紀錄批次接收器（執行緒本地湊滿 Chunk 後整塊寫入，消除鎖瓶頸）
pub trait CandidateSink: Send + Sync {
    fn write_batch(&self, batch: &[CandidateRecord]) -> Result<(), IoError>;
    fn flush(&self) -> Result<(), IoError>;
}

/// 3D 幾何快照接收器（僅對倖存孤島或單點實驗觸發）
pub trait MeshFrameSink: Send + Sync {
    fn write_mesh_frame(&self, frame_id: u64, mesh: &MeshView<'_>) -> Result<(), IoError>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ProgressSnapshot {
    pub evaluated: u64,
    pub total: u64,
    pub pruned_stage0: u64,
    pub pruned_stage1: u64,
    pub pruned_stage2: u64,
    pub survivors: u64,
}

pub trait TelemetryHook: Send + Sync {
    fn on_progress(&self, snap: ProgressSnapshot);
}

#[cfg(test)]
mod tests {
    use super::{IoError, MeshView, ProgressSnapshot};
    use crate::records::{CandidateRecord, EvalStage, Verdict};
    use crate::units::CandidateId;

    #[test]
    fn progress_snapshot_default_is_all_zero() {
        let snap = ProgressSnapshot::default();
        assert_eq!(snap.evaluated, 0);
        assert_eq!(snap.total, 0);
        assert_eq!(snap.pruned_stage0, 0);
        assert_eq!(snap.pruned_stage1, 0);
        assert_eq!(snap.pruned_stage2, 0);
        assert_eq!(snap.survivors, 0);
    }

    #[test]
    fn io_error_wraps_os_error_and_reports_length_mismatch() {
        let os = std::io::Error::other("synthetic");
        let wrapped = IoError::from(os);
        match wrapped {
            IoError::Os(inner) => assert_eq!(inner.kind(), std::io::ErrorKind::Other),
            other => panic!("unexpected IoError variant: {other:?}"),
        }

        let mismatch = IoError::LengthMismatch {
            expected: 104,
            actual: 96,
        };
        match mismatch {
            IoError::LengthMismatch { expected, actual } => {
                assert_eq!(expected, 104);
                assert_eq!(actual, 96);
            }
            other => panic!("unexpected IoError variant: {other:?}"),
        }

        let header = IoError::InvalidHeader("bad magic");
        match header {
            IoError::InvalidHeader(reason) => assert_eq!(reason, "bad magic"),
            other => panic!("unexpected IoError variant: {other:?}"),
        }
    }

    #[test]
    fn mesh_view_borrows_soa_slices_without_copying() {
        let coords_par = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        let coords_perp = [[0.0; 3], [0.5; 3]];
        let window_weight = [1.0, 0.75];
        let star0 = [0.25, 0.5];
        let edge_u = [0u32];
        let edge_v = [1u32];
        let star1 = [0.125];
        let view = MeshView {
            coords_par: &coords_par,
            coords_perp: &coords_perp,
            window_weight: &window_weight,
            star0: &star0,
            edge_u: &edge_u,
            edge_v: &edge_v,
            star1: &star1,
        };
        assert_eq!(view.coords_par.len(), 2);
        assert_eq!(view.window_weight[1], 0.75);
        assert_eq!(view.edge_u.len(), view.edge_v.len());
    }

    #[test]
    fn candidate_record_batch_is_slice_friendly() {
        // 僅驗證 sink 介面所需之批次切片型別可用（不實作任何 I/O）。
        let batch = [CandidateRecord::new_unevaluated(
            CandidateId(1),
            EvalStage::Stage0Topo,
            Verdict::Pruned,
            0,
            0.80,
            0.0,
            0.0,
            1.2591,
        )];
        let slice: &[CandidateRecord] = &batch;
        assert_eq!(slice.len(), 1);
    }
}
