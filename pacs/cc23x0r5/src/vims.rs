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
    _reserved7: [u8; 0xdc],
    flblck: Flblck,
    _reserved8: [u8; 0x02f8],
    cfg: Cfg,
    _reserved9: [u8; 0x10],
    wepra: Wepra,
    weprb: Weprb,
    _reserved11: [u8; 0x04],
    wepraux: Wepraux,
    flbstat: Flbstat,
    cchctrl: Cchctrl,
}
impl RegisterBlock {
    #[doc = "0x00 - Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x04 - Extended Description Register. This register provides configuration details of the IP to software drivers and end users."]
    #[inline(always)]
    pub const fn descex(&self) -> &Descex {
        &self.descex
    }
    #[doc = "0x08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn flws1t(&self) -> &Flws1t {
        &self.flws1t
    }
    #[doc = "0x0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn flws2t(&self) -> &Flws2t {
        &self.flws2t
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ptrmc0(&self) -> &Ptrmc0 {
        &self.ptrmc0
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn b0trmc1(&self) -> &B0trmc1 {
        &self.b0trmc1
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn b0trmc0(&self) -> &B0trmc0 {
        &self.b0trmc0
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn flblck(&self) -> &Flblck {
        &self.flblck
    }
    #[doc = "0x3fc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0x410 - Flash main region write/erase protection for first 32 sectors. Nth bit corresponds to the Nth sector. This register is sticky when written with value 0."]
    #[inline(always)]
    pub const fn wepra(&self) -> &Wepra {
        &self.wepra
    }
    #[doc = "0x414 - Flash main region write/erase protection for remaining sectors. Each bit corresponds to 8 sectors. Bit 0 corresponds to sector 32-39, bit 1 corresponds to sector 40-47 and so on. This register is sticky when written with value 0."]
    #[inline(always)]
    pub const fn weprb(&self) -> &Weprb {
        &self.weprb
    }
    #[doc = "0x41c - Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky when written with value 0."]
    #[inline(always)]
    pub const fn wepraux(&self) -> &Wepraux {
        &self.wepraux
    }
    #[doc = "0x420 - This register is used to indicate status of flash. This register is not retained."]
    #[inline(always)]
    pub const fn flbstat(&self) -> &Flbstat {
        &self.flbstat
    }
    #[doc = "0x424 - This register is used for enabling cache, prefetch and micropredictor units."]
    #[inline(always)]
    pub const fn cchctrl(&self) -> &Cchctrl {
        &self.cchctrl
    }
}
#[doc = "DESC (r) register accessor: Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
pub mod desc;
#[doc = "DESCEX (r) register accessor: Extended Description Register. This register provides configuration details of the IP to software drivers and end users.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@descex`]
module"]
#[doc(alias = "DESCEX")]
pub type Descex = crate::Reg<descex::DescexSpec>;
#[doc = "Extended Description Register. This register provides configuration details of the IP to software drivers and end users."]
pub mod descex;
#[doc = "FLWS1T (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flws1t::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flws1t::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flws1t`]
module"]
#[doc(alias = "FLWS1T")]
pub type Flws1t = crate::Reg<flws1t::Flws1tSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod flws1t;
#[doc = "FLWS2T (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flws2t::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flws2t::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flws2t`]
module"]
#[doc(alias = "FLWS2T")]
pub type Flws2t = crate::Reg<flws2t::Flws2tSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod flws2t;
#[doc = "PTRMC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ptrmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ptrmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ptrmc0`]
module"]
#[doc(alias = "PTRMC0")]
pub type Ptrmc0 = crate::Reg<ptrmc0::Ptrmc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ptrmc0;
#[doc = "B0TRMC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b0trmc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b0trmc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@b0trmc1`]
module"]
#[doc(alias = "B0TRMC1")]
pub type B0trmc1 = crate::Reg<b0trmc1::B0trmc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod b0trmc1;
#[doc = "B0TRMC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b0trmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b0trmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@b0trmc0`]
module"]
#[doc(alias = "B0TRMC0")]
pub type B0trmc0 = crate::Reg<b0trmc0::B0trmc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod b0trmc0;
#[doc = "FLBLCK (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flblck::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flblck::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flblck`]
module"]
#[doc(alias = "FLBLCK")]
pub type Flblck = crate::Reg<flblck::FlblckSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod flblck;
#[doc = "CFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
#[doc(alias = "CFG")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cfg;
#[doc = "WEPRA (rw) register accessor: Flash main region write/erase protection for first 32 sectors. Nth bit corresponds to the Nth sector. This register is sticky when written with value 0.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wepra::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wepra::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wepra`]
module"]
#[doc(alias = "WEPRA")]
pub type Wepra = crate::Reg<wepra::WepraSpec>;
#[doc = "Flash main region write/erase protection for first 32 sectors. Nth bit corresponds to the Nth sector. This register is sticky when written with value 0."]
pub mod wepra;
#[doc = "WEPRB (rw) register accessor: Flash main region write/erase protection for remaining sectors. Each bit corresponds to 8 sectors. Bit 0 corresponds to sector 32-39, bit 1 corresponds to sector 40-47 and so on. This register is sticky when written with value 0.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`weprb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`weprb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@weprb`]
module"]
#[doc(alias = "WEPRB")]
pub type Weprb = crate::Reg<weprb::WeprbSpec>;
#[doc = "Flash main region write/erase protection for remaining sectors. Each bit corresponds to 8 sectors. Bit 0 corresponds to sector 32-39, bit 1 corresponds to sector 40-47 and so on. This register is sticky when written with value 0."]
pub mod weprb;
#[doc = "WEPRAUX (rw) register accessor: Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky when written with value 0.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wepraux::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wepraux::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wepraux`]
module"]
#[doc(alias = "WEPRAUX")]
pub type Wepraux = crate::Reg<wepraux::WeprauxSpec>;
#[doc = "Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky when written with value 0."]
pub mod wepraux;
#[doc = "FLBSTAT (r) register accessor: This register is used to indicate status of flash. This register is not retained.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flbstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flbstat`]
module"]
#[doc(alias = "FLBSTAT")]
pub type Flbstat = crate::Reg<flbstat::FlbstatSpec>;
#[doc = "This register is used to indicate status of flash. This register is not retained."]
pub mod flbstat;
#[doc = "CCHCTRL (rw) register accessor: This register is used for enabling cache, prefetch and micropredictor units.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cchctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cchctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cchctrl`]
module"]
#[doc(alias = "CCHCTRL")]
pub type Cchctrl = crate::Reg<cchctrl::CchctrlSpec>;
#[doc = "This register is used for enabling cache, prefetch and micropredictor units."]
pub mod cchctrl;
