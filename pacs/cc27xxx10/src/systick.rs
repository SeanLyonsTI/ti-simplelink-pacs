#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    syst_csr: SystCsr,
    syst_rvr: SystRvr,
    syst_cvr: SystCvr,
    syst_calib: SystCalib,
}
impl RegisterBlock {
    #[doc = "0x00 - Controls and provides status date for the SysTick timer"]
    #[inline(always)]
    pub const fn syst_csr(&self) -> &SystCsr {
        &self.syst_csr
    }
    #[doc = "0x04 - Specifies the SysTick timer counter reload value"]
    #[inline(always)]
    pub const fn syst_rvr(&self) -> &SystRvr {
        &self.syst_rvr
    }
    #[doc = "0x08 - Contains the current value of the SysTick counter"]
    #[inline(always)]
    pub const fn syst_cvr(&self) -> &SystCvr {
        &self.syst_cvr
    }
    #[doc = "0x0c - Indicates the SysTick calibration value and parameters for the selected security state"]
    #[inline(always)]
    pub const fn syst_calib(&self) -> &SystCalib {
        &self.syst_calib
    }
}
#[doc = "SYST_CSR (rw) register accessor: Controls and provides status date for the SysTick timer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_csr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_csr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syst_csr`]
module"]
#[doc(alias = "SYST_CSR")]
pub type SystCsr = crate::Reg<syst_csr::SystCsrSpec>;
#[doc = "Controls and provides status date for the SysTick timer"]
pub mod syst_csr;
#[doc = "SYST_RVR (rw) register accessor: Specifies the SysTick timer counter reload value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_rvr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_rvr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syst_rvr`]
module"]
#[doc(alias = "SYST_RVR")]
pub type SystRvr = crate::Reg<syst_rvr::SystRvrSpec>;
#[doc = "Specifies the SysTick timer counter reload value"]
pub mod syst_rvr;
#[doc = "SYST_CVR (rw) register accessor: Contains the current value of the SysTick counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_cvr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_cvr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syst_cvr`]
module"]
#[doc(alias = "SYST_CVR")]
pub type SystCvr = crate::Reg<syst_cvr::SystCvrSpec>;
#[doc = "Contains the current value of the SysTick counter"]
pub mod syst_cvr;
#[doc = "SYST_CALIB (rw) register accessor: Indicates the SysTick calibration value and parameters for the selected security state\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_calib::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_calib::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syst_calib`]
module"]
#[doc(alias = "SYST_CALIB")]
pub type SystCalib = crate::Reg<syst_calib::SystCalibSpec>;
#[doc = "Indicates the SysTick calibration value and parameters for the selected security state"]
pub mod syst_calib;
