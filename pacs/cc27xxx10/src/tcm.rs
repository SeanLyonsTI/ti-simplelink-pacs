#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    descex: Descex,
    regwen: Regwen,
    wmcfg: Wmcfg,
    gsken0: Gsken0,
    gsken1: Gsken1,
}
impl RegisterBlock {
    #[doc = "0x00 - This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset."]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x04 - This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset."]
    #[inline(always)]
    pub const fn descex(&self) -> &Descex {
        &self.descex
    }
    #[doc = "0x08 - This register blocks writes to all the MMR of TCM once set. This register is protected by odd parity bit. It is sticky 1."]
    #[inline(always)]
    pub const fn regwen(&self) -> &Regwen {
        &self.regwen
    }
    #[doc = "0x0c - This register is used to configure SRAM and VIMS watermark. This register is protected by odd parity bits."]
    #[inline(always)]
    pub const fn wmcfg(&self) -> &Wmcfg {
        &self.wmcfg
    }
    #[doc = "0x10 - This register is used to store gasket configuration. This register is protected by odd parity bits."]
    #[inline(always)]
    pub const fn gsken0(&self) -> &Gsken0 {
        &self.gsken0
    }
    #[doc = "0x14 - This register is used to store gasket configuration. This register is protected by odd parity bits."]
    #[inline(always)]
    pub const fn gsken1(&self) -> &Gsken1 {
        &self.gsken1
    }
}
#[doc = "DESC (r) register accessor: This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset."]
pub mod desc;
#[doc = "DESCEX (r) register accessor: This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@descex`]
module"]
#[doc(alias = "DESCEX")]
pub type Descex = crate::Reg<descex::DescexSpec>;
#[doc = "This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset."]
pub mod descex;
#[doc = "REGWEN (rw) register accessor: This register blocks writes to all the MMR of TCM once set. This register is protected by odd parity bit. It is sticky 1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`regwen::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`regwen::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@regwen`]
module"]
#[doc(alias = "REGWEN")]
pub type Regwen = crate::Reg<regwen::RegwenSpec>;
#[doc = "This register blocks writes to all the MMR of TCM once set. This register is protected by odd parity bit. It is sticky 1."]
pub mod regwen;
#[doc = "WMCFG (rw) register accessor: This register is used to configure SRAM and VIMS watermark. This register is protected by odd parity bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wmcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wmcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wmcfg`]
module"]
#[doc(alias = "WMCFG")]
pub type Wmcfg = crate::Reg<wmcfg::WmcfgSpec>;
#[doc = "This register is used to configure SRAM and VIMS watermark. This register is protected by odd parity bits."]
pub mod wmcfg;
#[doc = "GSKEN0 (rw) register accessor: This register is used to store gasket configuration. This register is protected by odd parity bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gsken0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gsken0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gsken0`]
module"]
#[doc(alias = "GSKEN0")]
pub type Gsken0 = crate::Reg<gsken0::Gsken0Spec>;
#[doc = "This register is used to store gasket configuration. This register is protected by odd parity bits."]
pub mod gsken0;
#[doc = "GSKEN1 (rw) register accessor: This register is used to store gasket configuration. This register is protected by odd parity bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gsken1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gsken1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gsken1`]
module"]
#[doc(alias = "GSKEN1")]
pub type Gsken1 = crate::Reg<gsken1::Gsken1Spec>;
#[doc = "This register is used to store gasket configuration. This register is protected by odd parity bits."]
pub mod gsken1;
