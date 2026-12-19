//! 物理量綱強型別封裝（編譯期杜絕 GeV / eV / 普朗克長度 / 年 / 無量綱數誤混）。

/// 能量尺度（GeV）
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct GeV(pub f64);

/// 微小能量尺度（eV，專供微中子質量和 sum_m_nu 等低能觀測量防呆）
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct ElectronVolt(pub f64);

/// 普朗克長度單位（ell_P）
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct PlanckLen(pub f64);

/// 壽命（年，如質子衰變 tau_p）
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Years(pub f64);

/// 無量綱物理比值
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Dimensionless(pub f64);

/// 候選幾何全域確定性編號（確保多執行緒歸約位元一致）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CandidateId(pub u64);

#[cfg(test)]
mod tests {
    use super::{CandidateId, Dimensionless, ElectronVolt, GeV, PlanckLen, Years};

    #[test]
    fn dimension_newtypes_are_constructible_and_candidate_id_is_ord() {
        let energy = GeV(1.0e16);
        let decay = Years(2.4e34);
        let length = PlanckLen(80.9);
        let ratio = Dimensionless(43.36);
        let nu_mass = ElectronVolt(0.06);

        assert_eq!(energy.0, 1.0e16);
        assert_eq!(decay.0, 2.4e34);
        assert_eq!(length.0, 80.9);
        assert_eq!(ratio.0, 43.36);
        assert_eq!(nu_mass.0, 0.06);

        let mut ids = [CandidateId(3), CandidateId(1), CandidateId(2)];
        ids.sort();
        assert_eq!(ids, [CandidateId(1), CandidateId(2), CandidateId(3)]);
    }
}
