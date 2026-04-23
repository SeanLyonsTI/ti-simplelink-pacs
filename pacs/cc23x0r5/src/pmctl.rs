#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    descex: Descex,
    shtdwn: Shtdwn,
    slpctl: Slpctl,
    wusta: Wusta,
    vddrctl: Vddrctl,
    _reserved6: [u8; 0x08],
    sysfset: Sysfset,
    sysfclr: Sysfclr,
    sysfsta: Sysfsta,
    rstctl: Rstctl,
    rststa: Rststa,
    bootsta: Bootsta,
    _reserved12: [u8; 0x04],
    aonrsta1: Aonrsta1,
    aonrset1: Aonrset1,
    aonrclr1: Aonrclr1,
    _reserved15: [u8; 0x1c],
    etpp: Etpp,
    _reserved16: [u8; 0x14],
    retcfg0: Retcfg0,
    retcfg1: Retcfg1,
    retcfg2: Retcfg2,
    retcfg3: Retcfg3,
    retcfg4: Retcfg4,
    retcfg5: Retcfg5,
    retcfg6: Retcfg6,
    retcfg7: Retcfg7,
}
impl RegisterBlock {
    #[doc = "0x00 - Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x04 - Extended Description Register. This register shows ULL IP availability and memory size configuration."]
    #[inline(always)]
    pub const fn descex(&self) -> &Descex {
        &self.descex
    }
    #[doc = "0x08 - Shutdown Register. This register controls SHUTDOWN mode entry."]
    #[inline(always)]
    pub const fn shtdwn(&self) -> &Shtdwn {
        &self.shtdwn
    }
    #[doc = "0x0c - Sleep Control Register. This register controls I/O pad sleep mode. When I/O pad sleep mode is enabled all I/O pad outputs and I/O pad configurations are latched. Inputs are transparent if I/O pad is configured as input."]
    #[inline(always)]
    pub const fn slpctl(&self) -> &Slpctl {
        &self.slpctl
    }
    #[doc = "0x10 - Wakeup Status Register This register shows the device wakeup source. Used to distinguish between wakeup from STANDBY, SHUTDOWN and reset."]
    #[inline(always)]
    pub const fn wusta(&self) -> &Wusta {
        &self.wusta
    }
    #[doc = "0x14 - VDDR Control Register. This register contains VDDR regulator settings for the device."]
    #[inline(always)]
    pub const fn vddrctl(&self) -> &Vddrctl {
        &self.vddrctl
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sysfset(&self) -> &Sysfset {
        &self.sysfset
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sysfclr(&self) -> &Sysfclr {
        &self.sysfclr
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sysfsta(&self) -> &Sysfsta {
        &self.sysfsta
    }
    #[doc = "0x2c - Reset Control Register. This register configures and controls system reset."]
    #[inline(always)]
    pub const fn rstctl(&self) -> &Rstctl {
        &self.rstctl
    }
    #[doc = "0x30 - Reset Status. This register contains the reset source and SHUTDOWN wakeup source for the system. Check WUSTA.SRC first to ensure that wakeup from STANDBY is not set. The capture feature is not rearmed until all of the possible reset sources have been released and the result has been copied to this register. During the copy and rearm process it is one 24MHz period in which an eventual new system reset will be reported as Power on reset regardless of the root cause."]
    #[inline(always)]
    pub const fn rststa(&self) -> &Rststa {
        &self.rststa
    }
    #[doc = "0x34 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn bootsta(&self) -> &Bootsta {
        &self.bootsta
    }
    #[doc = "0x3c - AON Register Status 1. This register contains the general purpose AON flags for SW, and is updated through AONRSET1.FLAG and AONRCLR1.FLAG. The register is only reset on a POR event."]
    #[inline(always)]
    pub const fn aonrsta1(&self) -> &Aonrsta1 {
        &self.aonrsta1
    }
    #[doc = "0x40 - AON Register Set 1. This register sets the AON flags that can be read through AONRSTA1.FLAG."]
    #[inline(always)]
    pub const fn aonrset1(&self) -> &Aonrset1 {
        &self.aonrset1
    }
    #[doc = "0x44 - AON Register Clear 1. This register clears the AON flags that can be read through AONRSTA1.FLAG."]
    #[inline(always)]
    pub const fn aonrclr1(&self) -> &Aonrclr1 {
        &self.aonrclr1
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn etpp(&self) -> &Etpp {
        &self.etpp
    }
    #[doc = "0x7c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg0(&self) -> &Retcfg0 {
        &self.retcfg0
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg1(&self) -> &Retcfg1 {
        &self.retcfg1
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg2(&self) -> &Retcfg2 {
        &self.retcfg2
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg3(&self) -> &Retcfg3 {
        &self.retcfg3
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg4(&self) -> &Retcfg4 {
        &self.retcfg4
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg5(&self) -> &Retcfg5 {
        &self.retcfg5
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg6(&self) -> &Retcfg6 {
        &self.retcfg6
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn retcfg7(&self) -> &Retcfg7 {
        &self.retcfg7
    }
}
#[doc = "DESC (r) register accessor: Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
pub mod desc;
#[doc = "DESCEX (r) register accessor: Extended Description Register. This register shows ULL IP availability and memory size configuration.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@descex`]
module"]
#[doc(alias = "DESCEX")]
pub type Descex = crate::Reg<descex::DescexSpec>;
#[doc = "Extended Description Register. This register shows ULL IP availability and memory size configuration."]
pub mod descex;
#[doc = "SHTDWN (w) register accessor: Shutdown Register. This register controls SHUTDOWN mode entry.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`shtdwn::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@shtdwn`]
module"]
#[doc(alias = "SHTDWN")]
pub type Shtdwn = crate::Reg<shtdwn::ShtdwnSpec>;
#[doc = "Shutdown Register. This register controls SHUTDOWN mode entry."]
pub mod shtdwn;
#[doc = "SLPCTL (rw) register accessor: Sleep Control Register. This register controls I/O pad sleep mode. When I/O pad sleep mode is enabled all I/O pad outputs and I/O pad configurations are latched. Inputs are transparent if I/O pad is configured as input.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`slpctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`slpctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slpctl`]
module"]
#[doc(alias = "SLPCTL")]
pub type Slpctl = crate::Reg<slpctl::SlpctlSpec>;
#[doc = "Sleep Control Register. This register controls I/O pad sleep mode. When I/O pad sleep mode is enabled all I/O pad outputs and I/O pad configurations are latched. Inputs are transparent if I/O pad is configured as input."]
pub mod slpctl;
#[doc = "WUSTA (r) register accessor: Wakeup Status Register This register shows the device wakeup source. Used to distinguish between wakeup from STANDBY, SHUTDOWN and reset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wusta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wusta`]
module"]
#[doc(alias = "WUSTA")]
pub type Wusta = crate::Reg<wusta::WustaSpec>;
#[doc = "Wakeup Status Register This register shows the device wakeup source. Used to distinguish between wakeup from STANDBY, SHUTDOWN and reset."]
pub mod wusta;
#[doc = "VDDRCTL (rw) register accessor: VDDR Control Register. This register contains VDDR regulator settings for the device.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vddrctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vddrctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vddrctl`]
module"]
#[doc(alias = "VDDRCTL")]
pub type Vddrctl = crate::Reg<vddrctl::VddrctlSpec>;
#[doc = "VDDR Control Register. This register contains VDDR regulator settings for the device."]
pub mod vddrctl;
#[doc = "SYSFSET (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sysfset::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sysfset::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sysfset`]
module"]
#[doc(alias = "SYSFSET")]
pub type Sysfset = crate::Reg<sysfset::SysfsetSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sysfset;
#[doc = "SYSFCLR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sysfclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sysfclr`]
module"]
#[doc(alias = "SYSFCLR")]
pub type Sysfclr = crate::Reg<sysfclr::SysfclrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sysfclr;
#[doc = "SYSFSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sysfsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sysfsta`]
module"]
#[doc(alias = "SYSFSTA")]
pub type Sysfsta = crate::Reg<sysfsta::SysfstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sysfsta;
#[doc = "RSTCTL (rw) register accessor: Reset Control Register. This register configures and controls system reset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rstctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rstctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rstctl`]
module"]
#[doc(alias = "RSTCTL")]
pub type Rstctl = crate::Reg<rstctl::RstctlSpec>;
#[doc = "Reset Control Register. This register configures and controls system reset."]
pub mod rstctl;
#[doc = "RSTSTA (r) register accessor: Reset Status. This register contains the reset source and SHUTDOWN wakeup source for the system. Check WUSTA.SRC first to ensure that wakeup from STANDBY is not set. The capture feature is not rearmed until all of the possible reset sources have been released and the result has been copied to this register. During the copy and rearm process it is one 24MHz period in which an eventual new system reset will be reported as Power on reset regardless of the root cause.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rststa::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rststa`]
module"]
#[doc(alias = "RSTSTA")]
pub type Rststa = crate::Reg<rststa::RststaSpec>;
#[doc = "Reset Status. This register contains the reset source and SHUTDOWN wakeup source for the system. Check WUSTA.SRC first to ensure that wakeup from STANDBY is not set. The capture feature is not rearmed until all of the possible reset sources have been released and the result has been copied to this register. During the copy and rearm process it is one 24MHz period in which an eventual new system reset will be reported as Power on reset regardless of the root cause."]
pub mod rststa;
#[doc = "BOOTSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bootsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`bootsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bootsta`]
module"]
#[doc(alias = "BOOTSTA")]
pub type Bootsta = crate::Reg<bootsta::BootstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod bootsta;
#[doc = "AONRSTA1 (r) register accessor: AON Register Status 1. This register contains the general purpose AON flags for SW, and is updated through AONRSET1.FLAG and AONRCLR1.FLAG. The register is only reset on a POR event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aonrsta1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aonrsta1`]
module"]
#[doc(alias = "AONRSTA1")]
pub type Aonrsta1 = crate::Reg<aonrsta1::Aonrsta1Spec>;
#[doc = "AON Register Status 1. This register contains the general purpose AON flags for SW, and is updated through AONRSET1.FLAG and AONRCLR1.FLAG. The register is only reset on a POR event."]
pub mod aonrsta1;
#[doc = "AONRSET1 (rw) register accessor: AON Register Set 1. This register sets the AON flags that can be read through AONRSTA1.FLAG.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aonrset1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aonrset1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aonrset1`]
module"]
#[doc(alias = "AONRSET1")]
pub type Aonrset1 = crate::Reg<aonrset1::Aonrset1Spec>;
#[doc = "AON Register Set 1. This register sets the AON flags that can be read through AONRSTA1.FLAG."]
pub mod aonrset1;
#[doc = "AONRCLR1 (w) register accessor: AON Register Clear 1. This register clears the AON flags that can be read through AONRSTA1.FLAG.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aonrclr1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aonrclr1`]
module"]
#[doc(alias = "AONRCLR1")]
pub type Aonrclr1 = crate::Reg<aonrclr1::Aonrclr1Spec>;
#[doc = "AON Register Clear 1. This register clears the AON flags that can be read through AONRSTA1.FLAG."]
pub mod aonrclr1;
#[doc = "ETPP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`etpp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`etpp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@etpp`]
module"]
#[doc(alias = "ETPP")]
pub type Etpp = crate::Reg<etpp::EtppSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod etpp;
#[doc = "RETCFG0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg0`]
module"]
#[doc(alias = "RETCFG0")]
pub type Retcfg0 = crate::Reg<retcfg0::Retcfg0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg0;
#[doc = "RETCFG1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg1`]
module"]
#[doc(alias = "RETCFG1")]
pub type Retcfg1 = crate::Reg<retcfg1::Retcfg1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg1;
#[doc = "RETCFG2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg2`]
module"]
#[doc(alias = "RETCFG2")]
pub type Retcfg2 = crate::Reg<retcfg2::Retcfg2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg2;
#[doc = "RETCFG3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg3`]
module"]
#[doc(alias = "RETCFG3")]
pub type Retcfg3 = crate::Reg<retcfg3::Retcfg3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg3;
#[doc = "RETCFG4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg4`]
module"]
#[doc(alias = "RETCFG4")]
pub type Retcfg4 = crate::Reg<retcfg4::Retcfg4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg4;
#[doc = "RETCFG5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg5`]
module"]
#[doc(alias = "RETCFG5")]
pub type Retcfg5 = crate::Reg<retcfg5::Retcfg5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg5;
#[doc = "RETCFG6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg6`]
module"]
#[doc(alias = "RETCFG6")]
pub type Retcfg6 = crate::Reg<retcfg6::Retcfg6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg6;
#[doc = "RETCFG7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`retcfg7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`retcfg7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retcfg7`]
module"]
#[doc(alias = "RETCFG7")]
pub type Retcfg7 = crate::Reg<retcfg7::Retcfg7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod retcfg7;
