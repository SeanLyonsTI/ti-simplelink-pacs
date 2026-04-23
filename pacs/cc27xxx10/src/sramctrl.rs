#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    _reserved1: [u8; 0x60],
    dtb: Dtb,
    _reserved2: [u8; 0x98],
    cfg: Cfg,
    _reserved3: [u8; 0x0c],
    pardbg: Pardbg,
    parerr: Parerr,
}
impl RegisterBlock {
    #[doc = "0x00 - This register identifies the peripheral"]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x64 - This bit field is used to select DTB mux digital inputs"]
    #[inline(always)]
    pub const fn dtb(&self) -> &Dtb {
        &self.dtb
    }
    #[doc = "0x100 - Configuration Register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0x110 - Parity error check debug address setting"]
    #[inline(always)]
    pub const fn pardbg(&self) -> &Pardbg {
        &self.pardbg
    }
    #[doc = "0x114 - Parity error"]
    #[inline(always)]
    pub const fn parerr(&self) -> &Parerr {
        &self.parerr
    }
}
#[doc = "DESC (r) register accessor: This register identifies the peripheral\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "This register identifies the peripheral"]
pub mod desc;
#[doc = "DTB (rw) register accessor: This bit field is used to select DTB mux digital inputs\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtb`]
module"]
#[doc(alias = "DTB")]
pub type Dtb = crate::Reg<dtb::DtbSpec>;
#[doc = "This bit field is used to select DTB mux digital inputs"]
pub mod dtb;
#[doc = "CFG (rw) register accessor: Configuration Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
#[doc(alias = "CFG")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "Configuration Register"]
pub mod cfg;
#[doc = "PARDBG (rw) register accessor: Parity error check debug address setting\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pardbg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pardbg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pardbg`]
module"]
#[doc(alias = "PARDBG")]
pub type Pardbg = crate::Reg<pardbg::PardbgSpec>;
#[doc = "Parity error check debug address setting"]
pub mod pardbg;
#[doc = "PARERR (r) register accessor: Parity error\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`parerr::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@parerr`]
module"]
#[doc(alias = "PARERR")]
pub type Parerr = crate::Reg<parerr::ParerrSpec>;
#[doc = "Parity error"]
pub mod parerr;
