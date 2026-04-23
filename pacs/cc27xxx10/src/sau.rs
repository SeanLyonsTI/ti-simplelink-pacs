#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    sau_ctrl: SauCtrl,
    sau_type: SauType,
    sau_rnr: SauRnr,
    sau_rbar: SauRbar,
    sau_rlar: SauRlar,
    sfsr: Sfsr,
    sfar: Sfar,
}
impl RegisterBlock {
    #[doc = "0x00 - Allows enabling of the Security Attribution Unit"]
    #[inline(always)]
    pub const fn sau_ctrl(&self) -> &SauCtrl {
        &self.sau_ctrl
    }
    #[doc = "0x04 - Indicates the number of regions implemented by the Security Attribution Unit"]
    #[inline(always)]
    pub const fn sau_type(&self) -> &SauType {
        &self.sau_type
    }
    #[doc = "0x08 - Selects the region currently accessed by SAU_RBAR and SAU_RLAR"]
    #[inline(always)]
    pub const fn sau_rnr(&self) -> &SauRnr {
        &self.sau_rnr
    }
    #[doc = "0x0c - Provides indirect read and write access to the base address of the currently selected SAU region"]
    #[inline(always)]
    pub const fn sau_rbar(&self) -> &SauRbar {
        &self.sau_rbar
    }
    #[doc = "0x10 - Provides indirect read and write access to the limit address of the currently selected SAU region"]
    #[inline(always)]
    pub const fn sau_rlar(&self) -> &SauRlar {
        &self.sau_rlar
    }
    #[doc = "0x14 - Provides information about any security related faults"]
    #[inline(always)]
    pub const fn sfsr(&self) -> &Sfsr {
        &self.sfsr
    }
    #[doc = "0x18 - Shows the address of the memory location that caused a Security violation"]
    #[inline(always)]
    pub const fn sfar(&self) -> &Sfar {
        &self.sfar
    }
}
#[doc = "SAU_CTRL (rw) register accessor: Allows enabling of the Security Attribution Unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_ctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_ctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sau_ctrl`]
module"]
#[doc(alias = "SAU_CTRL")]
pub type SauCtrl = crate::Reg<sau_ctrl::SauCtrlSpec>;
#[doc = "Allows enabling of the Security Attribution Unit"]
pub mod sau_ctrl;
#[doc = "SAU_TYPE (rw) register accessor: Indicates the number of regions implemented by the Security Attribution Unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_type::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_type::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sau_type`]
module"]
#[doc(alias = "SAU_TYPE")]
pub type SauType = crate::Reg<sau_type::SauTypeSpec>;
#[doc = "Indicates the number of regions implemented by the Security Attribution Unit"]
pub mod sau_type;
#[doc = "SAU_RNR (rw) register accessor: Selects the region currently accessed by SAU_RBAR and SAU_RLAR\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_rnr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_rnr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sau_rnr`]
module"]
#[doc(alias = "SAU_RNR")]
pub type SauRnr = crate::Reg<sau_rnr::SauRnrSpec>;
#[doc = "Selects the region currently accessed by SAU_RBAR and SAU_RLAR"]
pub mod sau_rnr;
#[doc = "SAU_RBAR (rw) register accessor: Provides indirect read and write access to the base address of the currently selected SAU region\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_rbar::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_rbar::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sau_rbar`]
module"]
#[doc(alias = "SAU_RBAR")]
pub type SauRbar = crate::Reg<sau_rbar::SauRbarSpec>;
#[doc = "Provides indirect read and write access to the base address of the currently selected SAU region"]
pub mod sau_rbar;
#[doc = "SAU_RLAR (rw) register accessor: Provides indirect read and write access to the limit address of the currently selected SAU region\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_rlar::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_rlar::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sau_rlar`]
module"]
#[doc(alias = "SAU_RLAR")]
pub type SauRlar = crate::Reg<sau_rlar::SauRlarSpec>;
#[doc = "Provides indirect read and write access to the limit address of the currently selected SAU region"]
pub mod sau_rlar;
#[doc = "SFSR (rw) register accessor: Provides information about any security related faults\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sfsr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sfsr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sfsr`]
module"]
#[doc(alias = "SFSR")]
pub type Sfsr = crate::Reg<sfsr::SfsrSpec>;
#[doc = "Provides information about any security related faults"]
pub mod sfsr;
#[doc = "SFAR (rw) register accessor: Shows the address of the memory location that caused a Security violation\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sfar::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sfar::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sfar`]
module"]
#[doc(alias = "SFAR")]
pub type Sfar = crate::Reg<sfar::SfarSpec>;
#[doc = "Shows the address of the memory location that caused a Security violation"]
pub mod sfar;
