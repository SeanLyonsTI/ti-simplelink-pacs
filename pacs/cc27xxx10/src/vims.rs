#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    descex: Descex,
    flws1t: Flws1t,
    flws2t: Flws2t,
    _reserved4: [u8; 0x08],
    ptrmc0: Ptrmc0,
    b0trmc1: B0trmc1,
    b0trmc0: B0trmc0,
    b1trmc1: B1trmc1,
    b1trmc0: B1trmc0,
    _reserved9: [u8; 0xd4],
    flblck: Flblck,
    _reserved10: [u8; 0x02f8],
    cfg: Cfg,
    rdprmn: Rdprmn,
    rdprnmn: Rdprnmn,
    rdprtrm: Rdprtrm,
    rdpregr: Rdpregr,
    wepra: Wepra,
    weprb0: Weprb0,
    weprb1: Weprb1,
    wepraux: Wepraux,
    flbsta: Flbsta,
    cchctl: Cchctl,
    cchsta: Cchsta,
    _reserved22: [u8; 0x04],
    cnthit: Cnthit,
    cntmiss: Cntmiss,
    _reserved24: [u8; 0xc4],
    ctl: Ctl,
    _reserved25: [u8; 0x0300],
    dtb: Dtb,
}
impl RegisterBlock {
    #[doc = "0x00 - Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x04 - Extended Description Register.This register describes the configuration of VIMS."]
    #[inline(always)]
    pub const fn descex(&self) -> &Descex {
        &self.descex
    }
    #[doc = "0x08 - Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 1T mode."]
    #[inline(always)]
    pub const fn flws1t(&self) -> &Flws1t {
        &self.flws1t
    }
    #[doc = "0x0c - Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 2T mode. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn flws2t(&self) -> &Flws2t {
        &self.flws2t
    }
    #[doc = "0x18 - FLASH Pump trim Bank 0. This register stores different PUMP trims. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn ptrmc0(&self) -> &Ptrmc0 {
        &self.ptrmc0
    }
    #[doc = "0x1c - FLASH Bank 0 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn b0trmc1(&self) -> &B0trmc1 {
        &self.b0trmc1
    }
    #[doc = "0x20 - FLASH Bank 0 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn b0trmc0(&self) -> &B0trmc0 {
        &self.b0trmc0
    }
    #[doc = "0x24 - FLASH Bank 1 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn b1trmc1(&self) -> &B1trmc1 {
        &self.b1trmc1
    }
    #[doc = "0x28 - FLASH Bank 1 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn b1trmc0(&self) -> &B1trmc0 {
        &self.b1trmc0
    }
    #[doc = "0x100 - Flash Block. This register is used to block user read, write and erase operation to flash. This register is sticky 1 and writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn flblck(&self) -> &Flblck {
        &self.flblck
    }
    #[doc = "0x3fc - Configuration Register. This register is used for VIMS configuration. This register is writable only when CFG.LOCK is 1"]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0x400 - Read Protect Main. First 16KB of flash main region can be protected with granularity of 2KB. This register is sticky 0"]
    #[inline(always)]
    pub const fn rdprmn(&self) -> &Rdprmn {
        &self.rdprmn
    }
    #[doc = "0x404 - Read Protect Non-Main regions."]
    #[inline(always)]
    pub const fn rdprnmn(&self) -> &Rdprnmn {
        &self.rdprnmn
    }
    #[doc = "0x408 - Read Protect Trim"]
    #[inline(always)]
    pub const fn rdprtrm(&self) -> &Rdprtrm {
        &self.rdprtrm
    }
    #[doc = "0x40c - Read Protect ENGR. This register is sticky 0"]
    #[inline(always)]
    pub const fn rdpregr(&self) -> &Rdpregr {
        &self.rdpregr
    }
    #[doc = "0x410 - Write Erase Protect Main A. This register allows the first 32 sectors of the logical bank 0 main region to be protected from program or erase, with 1 bit protecting each sector (sector 0 to sector 31). This register is sticky 0"]
    #[inline(always)]
    pub const fn wepra(&self) -> &Wepra {
        &self.wepra
    }
    #[doc = "0x414 - Write Erase Protect Main Bank 0. This register allows physical bank 0 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 0 is logical bank 0 CTL.SWAP = 0. This register is sticky 0"]
    #[inline(always)]
    pub const fn weprb0(&self) -> &Weprb0 {
        &self.weprb0
    }
    #[doc = "0x418 - Write Erase Protect Main Bank 1. This register allows physical bank 1 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 1 is logical bank 0 CTL.SWAP = 1. This register is sticky 0"]
    #[inline(always)]
    pub const fn weprb1(&self) -> &Weprb1 {
        &self.weprb1
    }
    #[doc = "0x41c - Write Erase Protect Auxillary. Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky 0"]
    #[inline(always)]
    pub const fn wepraux(&self) -> &Wepraux {
        &self.wepraux
    }
    #[doc = "0x420 - Flash Status. This register is used to indicate status of flash."]
    #[inline(always)]
    pub const fn flbsta(&self) -> &Flbsta {
        &self.flbsta
    }
    #[doc = "0x424 - Cache Control Register. This register is used for cache control on code bus Interface. This register can only be written when CCHSTA.BUSY is 0"]
    #[inline(always)]
    pub const fn cchctl(&self) -> &Cchctl {
        &self.cchctl
    }
    #[doc = "0x428 - Cache Status. This register gives cache status"]
    #[inline(always)]
    pub const fn cchsta(&self) -> &Cchsta {
        &self.cchsta
    }
    #[doc = "0x430 - Cache Hit Counter"]
    #[inline(always)]
    pub const fn cnthit(&self) -> &Cnthit {
        &self.cnthit
    }
    #[doc = "0x434 - Cache Miss Counter"]
    #[inline(always)]
    pub const fn cntmiss(&self) -> &Cntmiss {
        &self.cntmiss
    }
    #[doc = "0x4fc - Control Register."]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x800 - Digital test bus control register. This register can be used to bring out IP internal signals to the pads for observation. 16 signals can be observed per select value."]
    #[inline(always)]
    pub const fn dtb(&self) -> &Dtb {
        &self.dtb
    }
}
#[doc = "DESC (r) register accessor: Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
pub mod desc;
#[doc = "DESCEX (r) register accessor: Extended Description Register.This register describes the configuration of VIMS.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@descex`]
module"]
#[doc(alias = "DESCEX")]
pub type Descex = crate::Reg<descex::DescexSpec>;
#[doc = "Extended Description Register.This register describes the configuration of VIMS."]
pub mod descex;
#[doc = "FLWS1T (rw) register accessor: Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 1T mode.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flws1t::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flws1t::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flws1t`]
module"]
#[doc(alias = "FLWS1T")]
pub type Flws1t = crate::Reg<flws1t::Flws1tSpec>;
#[doc = "Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 1T mode."]
pub mod flws1t;
#[doc = "FLWS2T (rw) register accessor: Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 2T mode. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flws2t::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flws2t::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flws2t`]
module"]
#[doc(alias = "FLWS2T")]
pub type Flws2t = crate::Reg<flws2t::Flws2tSpec>;
#[doc = "Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 2T mode. This register is writable only when CFG.LOCK is 1"]
pub mod flws2t;
#[doc = "PTRMC0 (rw) register accessor: FLASH Pump trim Bank 0. This register stores different PUMP trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ptrmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ptrmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ptrmc0`]
module"]
#[doc(alias = "PTRMC0")]
pub type Ptrmc0 = crate::Reg<ptrmc0::Ptrmc0Spec>;
#[doc = "FLASH Pump trim Bank 0. This register stores different PUMP trims. This register is writable only when CFG.LOCK is 1"]
pub mod ptrmc0;
#[doc = "B0TRMC1 (rw) register accessor: FLASH Bank 0 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b0trmc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b0trmc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@b0trmc1`]
module"]
#[doc(alias = "B0TRMC1")]
pub type B0trmc1 = crate::Reg<b0trmc1::B0trmc1Spec>;
#[doc = "FLASH Bank 0 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
pub mod b0trmc1;
#[doc = "B0TRMC0 (rw) register accessor: FLASH Bank 0 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b0trmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b0trmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@b0trmc0`]
module"]
#[doc(alias = "B0TRMC0")]
pub type B0trmc0 = crate::Reg<b0trmc0::B0trmc0Spec>;
#[doc = "FLASH Bank 0 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
pub mod b0trmc0;
#[doc = "B1TRMC1 (rw) register accessor: FLASH Bank 1 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b1trmc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b1trmc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@b1trmc1`]
module"]
#[doc(alias = "B1TRMC1")]
pub type B1trmc1 = crate::Reg<b1trmc1::B1trmc1Spec>;
#[doc = "FLASH Bank 1 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
pub mod b1trmc1;
#[doc = "B1TRMC0 (rw) register accessor: FLASH Bank 1 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b1trmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b1trmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@b1trmc0`]
module"]
#[doc(alias = "B1TRMC0")]
pub type B1trmc0 = crate::Reg<b1trmc0::B1trmc0Spec>;
#[doc = "FLASH Bank 1 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1"]
pub mod b1trmc0;
#[doc = "FLBLCK (rw) register accessor: Flash Block. This register is used to block user read, write and erase operation to flash. This register is sticky 1 and writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flblck::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flblck::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flblck`]
module"]
#[doc(alias = "FLBLCK")]
pub type Flblck = crate::Reg<flblck::FlblckSpec>;
#[doc = "Flash Block. This register is used to block user read, write and erase operation to flash. This register is sticky 1 and writable only when CFG.LOCK is 1"]
pub mod flblck;
#[doc = "CFG (rw) register accessor: Configuration Register. This register is used for VIMS configuration. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
#[doc(alias = "CFG")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "Configuration Register. This register is used for VIMS configuration. This register is writable only when CFG.LOCK is 1"]
pub mod cfg;
#[doc = "RDPRMN (rw) register accessor: Read Protect Main. First 16KB of flash main region can be protected with granularity of 2KB. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdprmn::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdprmn::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdprmn`]
module"]
#[doc(alias = "RDPRMN")]
pub type Rdprmn = crate::Reg<rdprmn::RdprmnSpec>;
#[doc = "Read Protect Main. First 16KB of flash main region can be protected with granularity of 2KB. This register is sticky 0"]
pub mod rdprmn;
#[doc = "RDPRNMN (rw) register accessor: Read Protect Non-Main regions.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdprnmn::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdprnmn::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdprnmn`]
module"]
#[doc(alias = "RDPRNMN")]
pub type Rdprnmn = crate::Reg<rdprnmn::RdprnmnSpec>;
#[doc = "Read Protect Non-Main regions."]
pub mod rdprnmn;
#[doc = "RDPRTRM (rw) register accessor: Read Protect Trim\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdprtrm::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdprtrm::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdprtrm`]
module"]
#[doc(alias = "RDPRTRM")]
pub type Rdprtrm = crate::Reg<rdprtrm::RdprtrmSpec>;
#[doc = "Read Protect Trim"]
pub mod rdprtrm;
#[doc = "RDPREGR (rw) register accessor: Read Protect ENGR. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdpregr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdpregr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdpregr`]
module"]
#[doc(alias = "RDPREGR")]
pub type Rdpregr = crate::Reg<rdpregr::RdpregrSpec>;
#[doc = "Read Protect ENGR. This register is sticky 0"]
pub mod rdpregr;
#[doc = "WEPRA (rw) register accessor: Write Erase Protect Main A. This register allows the first 32 sectors of the logical bank 0 main region to be protected from program or erase, with 1 bit protecting each sector (sector 0 to sector 31). This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wepra::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wepra::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wepra`]
module"]
#[doc(alias = "WEPRA")]
pub type Wepra = crate::Reg<wepra::WepraSpec>;
#[doc = "Write Erase Protect Main A. This register allows the first 32 sectors of the logical bank 0 main region to be protected from program or erase, with 1 bit protecting each sector (sector 0 to sector 31). This register is sticky 0"]
pub mod wepra;
#[doc = "WEPRB0 (rw) register accessor: Write Erase Protect Main Bank 0. This register allows physical bank 0 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 0 is logical bank 0 CTL.SWAP = 0. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`weprb0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`weprb0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@weprb0`]
module"]
#[doc(alias = "WEPRB0")]
pub type Weprb0 = crate::Reg<weprb0::Weprb0Spec>;
#[doc = "Write Erase Protect Main Bank 0. This register allows physical bank 0 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 0 is logical bank 0 CTL.SWAP = 0. This register is sticky 0"]
pub mod weprb0;
#[doc = "WEPRB1 (rw) register accessor: Write Erase Protect Main Bank 1. This register allows physical bank 1 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 1 is logical bank 0 CTL.SWAP = 1. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`weprb1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`weprb1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@weprb1`]
module"]
#[doc(alias = "WEPRB1")]
pub type Weprb1 = crate::Reg<weprb1::Weprb1Spec>;
#[doc = "Write Erase Protect Main Bank 1. This register allows physical bank 1 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 1 is logical bank 0 CTL.SWAP = 1. This register is sticky 0"]
pub mod weprb1;
#[doc = "WEPRAUX (rw) register accessor: Write Erase Protect Auxillary. Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wepraux::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wepraux::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wepraux`]
module"]
#[doc(alias = "WEPRAUX")]
pub type Wepraux = crate::Reg<wepraux::WeprauxSpec>;
#[doc = "Write Erase Protect Auxillary. Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky 0"]
pub mod wepraux;
#[doc = "FLBSTA (r) register accessor: Flash Status. This register is used to indicate status of flash.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flbsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flbsta`]
module"]
#[doc(alias = "FLBSTA")]
pub type Flbsta = crate::Reg<flbsta::FlbstaSpec>;
#[doc = "Flash Status. This register is used to indicate status of flash."]
pub mod flbsta;
#[doc = "CCHCTL (rw) register accessor: Cache Control Register. This register is used for cache control on code bus Interface. This register can only be written when CCHSTA.BUSY is 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cchctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cchctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cchctl`]
module"]
#[doc(alias = "CCHCTL")]
pub type Cchctl = crate::Reg<cchctl::CchctlSpec>;
#[doc = "Cache Control Register. This register is used for cache control on code bus Interface. This register can only be written when CCHSTA.BUSY is 0"]
pub mod cchctl;
#[doc = "CCHSTA (r) register accessor: Cache Status. This register gives cache status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cchsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cchsta`]
module"]
#[doc(alias = "CCHSTA")]
pub type Cchsta = crate::Reg<cchsta::CchstaSpec>;
#[doc = "Cache Status. This register gives cache status"]
pub mod cchsta;
#[doc = "CNTHIT (r) register accessor: Cache Hit Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cnthit::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cnthit`]
module"]
#[doc(alias = "CNTHIT")]
pub type Cnthit = crate::Reg<cnthit::CnthitSpec>;
#[doc = "Cache Hit Counter"]
pub mod cnthit;
#[doc = "CNTMISS (r) register accessor: Cache Miss Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cntmiss::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cntmiss`]
module"]
#[doc(alias = "CNTMISS")]
pub type Cntmiss = crate::Reg<cntmiss::CntmissSpec>;
#[doc = "Cache Miss Counter"]
pub mod cntmiss;
#[doc = "CTL (rw) register accessor: Control Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`]
module"]
#[doc(alias = "CTL")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "Control Register."]
pub mod ctl;
#[doc = "DTB (rw) register accessor: Digital test bus control register. This register can be used to bring out IP internal signals to the pads for observation. 16 signals can be observed per select value.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtb`]
module"]
#[doc(alias = "DTB")]
pub type Dtb = crate::Reg<dtb::DtbSpec>;
#[doc = "Digital test bus control register. This register can be used to bring out IP internal signals to the pads for observation. 16 signals can be observed per select value."]
pub mod dtb;
