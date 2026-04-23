#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    descex: Descex,
    _reserved2: [u8; 0x3c],
    imask: Imask,
    _reserved3: [u8; 0x04],
    ris: Ris,
    _reserved4: [u8; 0x04],
    mis: Mis,
    _reserved5: [u8; 0x04],
    iset: Iset,
    _reserved6: [u8; 0x04],
    iclr: Iclr,
    _reserved7: [u8; 0x04],
    imset: Imset,
    _reserved8: [u8; 0x04],
    imclr: Imclr,
    _reserved9: [u8; 0x88],
    dout3_0: Dout3_0,
    dout7_4: Dout7_4,
    dout11_8: Dout11_8,
    dout15_12: Dout15_12,
    dout19_16: Dout19_16,
    dout23_20: Dout23_20,
    dout27_24: Dout27_24,
    dout31_28: Dout31_28,
    _reserved17: [u8; 0xe0],
    dout31_0: Dout31_0,
    _reserved18: [u8; 0x0c],
    doutset31_0: Doutset31_0,
    _reserved19: [u8; 0x0c],
    doutclr31_0: Doutclr31_0,
    _reserved20: [u8; 0x0c],
    douttgl31_0: Douttgl31_0,
    _reserved21: [u8; 0xcc],
    douttgl3_0: Douttgl3_0,
    douttgl7_4: Douttgl7_4,
    douttgl11_8: Douttgl11_8,
    douttgl15_12: Douttgl15_12,
    douttgl19_16: Douttgl19_16,
    douttgl23_20: Douttgl23_20,
    douttgl27_24: Douttgl27_24,
    douttgl31_28: Douttgl31_28,
    _reserved29: [u8; 0xe0],
    doe3_0: Doe3_0,
    doe7_4: Doe7_4,
    doe11_8: Doe11_8,
    doe15_12: Doe15_12,
    doe19_16: Doe19_16,
    doe23_20: Doe23_20,
    doe27_24: Doe27_24,
    doe31_28: Doe31_28,
    _reserved37: [u8; 0xe0],
    doe31_0: Doe31_0,
    _reserved38: [u8; 0x0c],
    doeset31_0: Doeset31_0,
    _reserved39: [u8; 0x0c],
    doeclr31_0: Doeclr31_0,
    _reserved40: [u8; 0x0c],
    doetgl31_0: Doetgl31_0,
    _reserved41: [u8; 0xcc],
    din3_0: Din3_0,
    din7_4: Din7_4,
    din11_8: Din11_8,
    din15_12: Din15_12,
    din19_16: Din19_16,
    din23_20: Din23_20,
    din27_24: Din27_24,
    din31_28: Din31_28,
    _reserved49: [u8; 0xe0],
    din31_0: Din31_0,
    _reserved50: [u8; 0xfc],
    evtcfg: Evtcfg,
    _reserved51: [u8; 0x0c],
    evtcfg1: Evtcfg1,
}
impl RegisterBlock {
    #[doc = "0x00 - Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x04 - Provide IP-specific instance information"]
    #[inline(always)]
    pub const fn descex(&self) -> &Descex {
        &self.descex
    }
    #[doc = "0x44 - Interrupt mask for DIO pins"]
    #[inline(always)]
    pub const fn imask(&self) -> &Imask {
        &self.imask
    }
    #[doc = "0x4c - Raw interrupt flag for DIO pins"]
    #[inline(always)]
    pub const fn ris(&self) -> &Ris {
        &self.ris
    }
    #[doc = "0x54 - Masked interrupt flag for DIO pins"]
    #[inline(always)]
    pub const fn mis(&self) -> &Mis {
        &self.mis
    }
    #[doc = "0x5c - Set interrupt flag in RIS by writing a one"]
    #[inline(always)]
    pub const fn iset(&self) -> &Iset {
        &self.iset
    }
    #[doc = "0x64 - Clear interrupt flag in RIS by writing a one"]
    #[inline(always)]
    pub const fn iclr(&self) -> &Iclr {
        &self.iclr
    }
    #[doc = "0x6c - Set interrupt mask in IMASK by writing a one"]
    #[inline(always)]
    pub const fn imset(&self) -> &Imset {
        &self.imset
    }
    #[doc = "0x74 - Clear interrupt mask in IMASK by writing a one"]
    #[inline(always)]
    pub const fn imclr(&self) -> &Imclr {
        &self.imclr
    }
    #[doc = "0x100 - Alias register for byte access to DOUT31_0\\[3:0\\]
bits."]
    #[inline(always)]
    pub const fn dout3_0(&self) -> &Dout3_0 {
        &self.dout3_0
    }
    #[doc = "0x104 - Alias register for byte access to DOUT31_0\\[7:4\\]
bits"]
    #[inline(always)]
    pub const fn dout7_4(&self) -> &Dout7_4 {
        &self.dout7_4
    }
    #[doc = "0x108 - Alias register for byte access to DOUT31_0\\[11:8\\]
bits"]
    #[inline(always)]
    pub const fn dout11_8(&self) -> &Dout11_8 {
        &self.dout11_8
    }
    #[doc = "0x10c - Alias register for byte access to DOUT31_0\\[15:12\\]
bits"]
    #[inline(always)]
    pub const fn dout15_12(&self) -> &Dout15_12 {
        &self.dout15_12
    }
    #[doc = "0x110 - Alias register for byte access to DOUT31_0\\[19:16\\]
bits"]
    #[inline(always)]
    pub const fn dout19_16(&self) -> &Dout19_16 {
        &self.dout19_16
    }
    #[doc = "0x114 - Alias register for byte access to DOUT31_0\\[23:20\\]
bits"]
    #[inline(always)]
    pub const fn dout23_20(&self) -> &Dout23_20 {
        &self.dout23_20
    }
    #[doc = "0x118 - Alias register for byte access to DOUT31_0\\[27:24\\]
bits"]
    #[inline(always)]
    pub const fn dout27_24(&self) -> &Dout27_24 {
        &self.dout27_24
    }
    #[doc = "0x11c - Alias register for byte access to DOUT31_0\\[31:28\\]
bits"]
    #[inline(always)]
    pub const fn dout31_28(&self) -> &Dout31_28 {
        &self.dout31_28
    }
    #[doc = "0x200 - Data Output for DIO 31 to 0 pins."]
    #[inline(always)]
    pub const fn dout31_0(&self) -> &Dout31_0 {
        &self.dout31_0
    }
    #[doc = "0x210 - Alias regiser to set the corresponding bits of DOUT31_0 register."]
    #[inline(always)]
    pub const fn doutset31_0(&self) -> &Doutset31_0 {
        &self.doutset31_0
    }
    #[doc = "0x220 - Alias regiser to clear the corresponding bits of DOUT31_0 register."]
    #[inline(always)]
    pub const fn doutclr31_0(&self) -> &Doutclr31_0 {
        &self.doutclr31_0
    }
    #[doc = "0x230 - Alias regiser to toggle the corresponding bits of DOUT31_0 register."]
    #[inline(always)]
    pub const fn douttgl31_0(&self) -> &Douttgl31_0 {
        &self.douttgl31_0
    }
    #[doc = "0x300 - Alias regiser to toggle the corresponding bits of DOUT31_0\\[3:0\\]
register."]
    #[inline(always)]
    pub const fn douttgl3_0(&self) -> &Douttgl3_0 {
        &self.douttgl3_0
    }
    #[doc = "0x304 - Alias regiser to toggle the corresponding bits of DOUT31_0\\[7:4\\]
register."]
    #[inline(always)]
    pub const fn douttgl7_4(&self) -> &Douttgl7_4 {
        &self.douttgl7_4
    }
    #[doc = "0x308 - Alias regiser to toggle the corresponding bits of DOUT31_0\\[11:8\\]
register."]
    #[inline(always)]
    pub const fn douttgl11_8(&self) -> &Douttgl11_8 {
        &self.douttgl11_8
    }
    #[doc = "0x30c - Alias regiser to toggle the corresponding bits of DOUT31_0\\[15:12\\]
register."]
    #[inline(always)]
    pub const fn douttgl15_12(&self) -> &Douttgl15_12 {
        &self.douttgl15_12
    }
    #[doc = "0x310 - Alias regiser to toggle the corresponding bits of DOUT31_0\\[19:16\\]
register."]
    #[inline(always)]
    pub const fn douttgl19_16(&self) -> &Douttgl19_16 {
        &self.douttgl19_16
    }
    #[doc = "0x314 - Alias regiser to toggle the corresponding bits of DOUT31_0\\[23:20\\]
register."]
    #[inline(always)]
    pub const fn douttgl23_20(&self) -> &Douttgl23_20 {
        &self.douttgl23_20
    }
    #[doc = "0x318 - Alias regiser to toggle the corresponding bits of DOUT31_0\\[27:24\\]
register."]
    #[inline(always)]
    pub const fn douttgl27_24(&self) -> &Douttgl27_24 {
        &self.douttgl27_24
    }
    #[doc = "0x31c - Alias regiser to toggle the corresponding bits of DOUT31_0\\[31:28\\]
register."]
    #[inline(always)]
    pub const fn douttgl31_28(&self) -> &Douttgl31_28 {
        &self.douttgl31_28
    }
    #[doc = "0x400 - Alias register for byte access to DOE31_0\\[3:0\\]
bits."]
    #[inline(always)]
    pub const fn doe3_0(&self) -> &Doe3_0 {
        &self.doe3_0
    }
    #[doc = "0x404 - Alias register for byte access to DOE31_0\\[7:4\\]
bits."]
    #[inline(always)]
    pub const fn doe7_4(&self) -> &Doe7_4 {
        &self.doe7_4
    }
    #[doc = "0x408 - Alias register for byte access to DOE31_0\\[11:8\\]
bits."]
    #[inline(always)]
    pub const fn doe11_8(&self) -> &Doe11_8 {
        &self.doe11_8
    }
    #[doc = "0x40c - Alias register for byte access to DOE31_0\\[15:12\\]
bits."]
    #[inline(always)]
    pub const fn doe15_12(&self) -> &Doe15_12 {
        &self.doe15_12
    }
    #[doc = "0x410 - Alias register for byte access to DOE31_0\\[19:16\\]
bits."]
    #[inline(always)]
    pub const fn doe19_16(&self) -> &Doe19_16 {
        &self.doe19_16
    }
    #[doc = "0x414 - Alias register for byte access to DOE31_0\\[23:20\\]
bits."]
    #[inline(always)]
    pub const fn doe23_20(&self) -> &Doe23_20 {
        &self.doe23_20
    }
    #[doc = "0x418 - Alias register for byte access to DOE31_0\\[24:27\\]
bits."]
    #[inline(always)]
    pub const fn doe27_24(&self) -> &Doe27_24 {
        &self.doe27_24
    }
    #[doc = "0x41c - Alias register for byte access to DOE31_0\\[31:28\\]
bits."]
    #[inline(always)]
    pub const fn doe31_28(&self) -> &Doe31_28 {
        &self.doe31_28
    }
    #[doc = "0x500 - Data output enable for DIO 31 to 0 pins."]
    #[inline(always)]
    pub const fn doe31_0(&self) -> &Doe31_0 {
        &self.doe31_0
    }
    #[doc = "0x510 - Alias regiser to set the corresponding bits of DOE31_0 register."]
    #[inline(always)]
    pub const fn doeset31_0(&self) -> &Doeset31_0 {
        &self.doeset31_0
    }
    #[doc = "0x520 - Alias regiser to clear the corresponding bits of DOE31_0 register."]
    #[inline(always)]
    pub const fn doeclr31_0(&self) -> &Doeclr31_0 {
        &self.doeclr31_0
    }
    #[doc = "0x530 - Alias regiser to toggle the corresponding bits of DOE31_0 register."]
    #[inline(always)]
    pub const fn doetgl31_0(&self) -> &Doetgl31_0 {
        &self.doetgl31_0
    }
    #[doc = "0x600 - Alias register for byte access to DIN31_0\\[3:0\\]
bits."]
    #[inline(always)]
    pub const fn din3_0(&self) -> &Din3_0 {
        &self.din3_0
    }
    #[doc = "0x604 - Alias register for byte access to DIN31_0\\[7:4\\]
bits."]
    #[inline(always)]
    pub const fn din7_4(&self) -> &Din7_4 {
        &self.din7_4
    }
    #[doc = "0x608 - Alias register for byte access to DIN31_0\\[11:8\\]
bits."]
    #[inline(always)]
    pub const fn din11_8(&self) -> &Din11_8 {
        &self.din11_8
    }
    #[doc = "0x60c - Alias register for byte access to DIN31_0\\[15:12\\]
bits."]
    #[inline(always)]
    pub const fn din15_12(&self) -> &Din15_12 {
        &self.din15_12
    }
    #[doc = "0x610 - Alias register for byte access to DIN31_0\\[19:16\\]
bits."]
    #[inline(always)]
    pub const fn din19_16(&self) -> &Din19_16 {
        &self.din19_16
    }
    #[doc = "0x614 - Alias register for byte access to DIN31_0\\[23:20\\]
bits."]
    #[inline(always)]
    pub const fn din23_20(&self) -> &Din23_20 {
        &self.din23_20
    }
    #[doc = "0x618 - Alias register for byte access to DIN31_0\\[24:27\\]
bits."]
    #[inline(always)]
    pub const fn din27_24(&self) -> &Din27_24 {
        &self.din27_24
    }
    #[doc = "0x61c - Alias register for byte access to DIN31_0\\[31:28\\]
bits."]
    #[inline(always)]
    pub const fn din31_28(&self) -> &Din31_28 {
        &self.din31_28
    }
    #[doc = "0x700 - Data input from DIO 31 to 0 pins."]
    #[inline(always)]
    pub const fn din31_0(&self) -> &Din31_0 {
        &self.din31_0
    }
    #[doc = "0x800 - Event configuration 0. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event."]
    #[inline(always)]
    pub const fn evtcfg(&self) -> &Evtcfg {
        &self.evtcfg
    }
    #[doc = "0x810 - Event configuration 1. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event."]
    #[inline(always)]
    pub const fn evtcfg1(&self) -> &Evtcfg1 {
        &self.evtcfg1
    }
}
#[doc = "DESC (r) register accessor: Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
pub mod desc;
#[doc = "DESCEX (r) register accessor: Provide IP-specific instance information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@descex`]
module"]
#[doc(alias = "DESCEX")]
pub type Descex = crate::Reg<descex::DescexSpec>;
#[doc = "Provide IP-specific instance information"]
pub mod descex;
#[doc = "IMASK (rw) register accessor: Interrupt mask for DIO pins\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imask`]
module"]
#[doc(alias = "IMASK")]
pub type Imask = crate::Reg<imask::ImaskSpec>;
#[doc = "Interrupt mask for DIO pins"]
pub mod imask;
#[doc = "RIS (r) register accessor: Raw interrupt flag for DIO pins\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ris::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ris`]
module"]
#[doc(alias = "RIS")]
pub type Ris = crate::Reg<ris::RisSpec>;
#[doc = "Raw interrupt flag for DIO pins"]
pub mod ris;
#[doc = "MIS (r) register accessor: Masked interrupt flag for DIO pins\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mis::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mis`]
module"]
#[doc(alias = "MIS")]
pub type Mis = crate::Reg<mis::MisSpec>;
#[doc = "Masked interrupt flag for DIO pins"]
pub mod mis;
#[doc = "ISET (w) register accessor: Set interrupt flag in RIS by writing a one\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iset`]
module"]
#[doc(alias = "ISET")]
pub type Iset = crate::Reg<iset::IsetSpec>;
#[doc = "Set interrupt flag in RIS by writing a one"]
pub mod iset;
#[doc = "ICLR (w) register accessor: Clear interrupt flag in RIS by writing a one\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iclr`]
module"]
#[doc(alias = "ICLR")]
pub type Iclr = crate::Reg<iclr::IclrSpec>;
#[doc = "Clear interrupt flag in RIS by writing a one"]
pub mod iclr;
#[doc = "IMSET (w) register accessor: Set interrupt mask in IMASK by writing a one\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imset`]
module"]
#[doc(alias = "IMSET")]
pub type Imset = crate::Reg<imset::ImsetSpec>;
#[doc = "Set interrupt mask in IMASK by writing a one"]
pub mod imset;
#[doc = "IMCLR (w) register accessor: Clear interrupt mask in IMASK by writing a one\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imclr`]
module"]
#[doc(alias = "IMCLR")]
pub type Imclr = crate::Reg<imclr::ImclrSpec>;
#[doc = "Clear interrupt mask in IMASK by writing a one"]
pub mod imclr;
#[doc = "DOUT3_0 (rw) register accessor: Alias register for byte access to DOUT31_0\\[3:0\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout3_0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout3_0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout3_0`]
module"]
#[doc(alias = "DOUT3_0")]
pub type Dout3_0 = crate::Reg<dout3_0::Dout3_0Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[3:0\\]
bits."]
pub mod dout3_0;
#[doc = "DOUT7_4 (rw) register accessor: Alias register for byte access to DOUT31_0\\[7:4\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout7_4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout7_4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout7_4`]
module"]
#[doc(alias = "DOUT7_4")]
pub type Dout7_4 = crate::Reg<dout7_4::Dout7_4Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[7:4\\]
bits"]
pub mod dout7_4;
#[doc = "DOUT11_8 (rw) register accessor: Alias register for byte access to DOUT31_0\\[11:8\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout11_8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout11_8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout11_8`]
module"]
#[doc(alias = "DOUT11_8")]
pub type Dout11_8 = crate::Reg<dout11_8::Dout11_8Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[11:8\\]
bits"]
pub mod dout11_8;
#[doc = "DOUT15_12 (rw) register accessor: Alias register for byte access to DOUT31_0\\[15:12\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout15_12::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout15_12::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout15_12`]
module"]
#[doc(alias = "DOUT15_12")]
pub type Dout15_12 = crate::Reg<dout15_12::Dout15_12Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[15:12\\]
bits"]
pub mod dout15_12;
#[doc = "DOUT19_16 (rw) register accessor: Alias register for byte access to DOUT31_0\\[19:16\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout19_16::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout19_16::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout19_16`]
module"]
#[doc(alias = "DOUT19_16")]
pub type Dout19_16 = crate::Reg<dout19_16::Dout19_16Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[19:16\\]
bits"]
pub mod dout19_16;
#[doc = "DOUT23_20 (rw) register accessor: Alias register for byte access to DOUT31_0\\[23:20\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout23_20::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout23_20::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout23_20`]
module"]
#[doc(alias = "DOUT23_20")]
pub type Dout23_20 = crate::Reg<dout23_20::Dout23_20Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[23:20\\]
bits"]
pub mod dout23_20;
#[doc = "DOUT27_24 (rw) register accessor: Alias register for byte access to DOUT31_0\\[27:24\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout27_24::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout27_24::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout27_24`]
module"]
#[doc(alias = "DOUT27_24")]
pub type Dout27_24 = crate::Reg<dout27_24::Dout27_24Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[27:24\\]
bits"]
pub mod dout27_24;
#[doc = "DOUT31_28 (rw) register accessor: Alias register for byte access to DOUT31_0\\[31:28\\]
bits\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout31_28::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout31_28::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout31_28`]
module"]
#[doc(alias = "DOUT31_28")]
pub type Dout31_28 = crate::Reg<dout31_28::Dout31_28Spec>;
#[doc = "Alias register for byte access to DOUT31_0\\[31:28\\]
bits"]
pub mod dout31_28;
#[doc = "DOUT31_0 (rw) register accessor: Data Output for DIO 31 to 0 pins.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dout31_0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dout31_0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dout31_0`]
module"]
#[doc(alias = "DOUT31_0")]
pub type Dout31_0 = crate::Reg<dout31_0::Dout31_0Spec>;
#[doc = "Data Output for DIO 31 to 0 pins."]
pub mod dout31_0;
#[doc = "DOUTSET31_0 (w) register accessor: Alias regiser to set the corresponding bits of DOUT31_0 register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doutset31_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doutset31_0`]
module"]
#[doc(alias = "DOUTSET31_0")]
pub type Doutset31_0 = crate::Reg<doutset31_0::Doutset31_0Spec>;
#[doc = "Alias regiser to set the corresponding bits of DOUT31_0 register."]
pub mod doutset31_0;
#[doc = "DOUTCLR31_0 (w) register accessor: Alias regiser to clear the corresponding bits of DOUT31_0 register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doutclr31_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doutclr31_0`]
module"]
#[doc(alias = "DOUTCLR31_0")]
pub type Doutclr31_0 = crate::Reg<doutclr31_0::Doutclr31_0Spec>;
#[doc = "Alias regiser to clear the corresponding bits of DOUT31_0 register."]
pub mod doutclr31_0;
#[doc = "DOUTTGL31_0 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0 register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl31_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl31_0`]
module"]
#[doc(alias = "DOUTTGL31_0")]
pub type Douttgl31_0 = crate::Reg<douttgl31_0::Douttgl31_0Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0 register."]
pub mod douttgl31_0;
#[doc = "DOUTTGL3_0 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[3:0\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl3_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl3_0`]
module"]
#[doc(alias = "DOUTTGL3_0")]
pub type Douttgl3_0 = crate::Reg<douttgl3_0::Douttgl3_0Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[3:0\\]
register."]
pub mod douttgl3_0;
#[doc = "DOUTTGL7_4 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[7:4\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl7_4::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl7_4`]
module"]
#[doc(alias = "DOUTTGL7_4")]
pub type Douttgl7_4 = crate::Reg<douttgl7_4::Douttgl7_4Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[7:4\\]
register."]
pub mod douttgl7_4;
#[doc = "DOUTTGL11_8 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[11:8\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl11_8::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl11_8`]
module"]
#[doc(alias = "DOUTTGL11_8")]
pub type Douttgl11_8 = crate::Reg<douttgl11_8::Douttgl11_8Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[11:8\\]
register."]
pub mod douttgl11_8;
#[doc = "DOUTTGL15_12 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[15:12\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl15_12::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl15_12`]
module"]
#[doc(alias = "DOUTTGL15_12")]
pub type Douttgl15_12 = crate::Reg<douttgl15_12::Douttgl15_12Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[15:12\\]
register."]
pub mod douttgl15_12;
#[doc = "DOUTTGL19_16 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[19:16\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl19_16::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl19_16`]
module"]
#[doc(alias = "DOUTTGL19_16")]
pub type Douttgl19_16 = crate::Reg<douttgl19_16::Douttgl19_16Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[19:16\\]
register."]
pub mod douttgl19_16;
#[doc = "DOUTTGL23_20 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[23:20\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl23_20::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl23_20`]
module"]
#[doc(alias = "DOUTTGL23_20")]
pub type Douttgl23_20 = crate::Reg<douttgl23_20::Douttgl23_20Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[23:20\\]
register."]
pub mod douttgl23_20;
#[doc = "DOUTTGL27_24 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[27:24\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl27_24::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl27_24`]
module"]
#[doc(alias = "DOUTTGL27_24")]
pub type Douttgl27_24 = crate::Reg<douttgl27_24::Douttgl27_24Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[27:24\\]
register."]
pub mod douttgl27_24;
#[doc = "DOUTTGL31_28 (w) register accessor: Alias regiser to toggle the corresponding bits of DOUT31_0\\[31:28\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl31_28::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@douttgl31_28`]
module"]
#[doc(alias = "DOUTTGL31_28")]
pub type Douttgl31_28 = crate::Reg<douttgl31_28::Douttgl31_28Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[31:28\\]
register."]
pub mod douttgl31_28;
#[doc = "DOE3_0 (rw) register accessor: Alias register for byte access to DOE31_0\\[3:0\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe3_0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe3_0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe3_0`]
module"]
#[doc(alias = "DOE3_0")]
pub type Doe3_0 = crate::Reg<doe3_0::Doe3_0Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[3:0\\]
bits."]
pub mod doe3_0;
#[doc = "DOE7_4 (rw) register accessor: Alias register for byte access to DOE31_0\\[7:4\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe7_4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe7_4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe7_4`]
module"]
#[doc(alias = "DOE7_4")]
pub type Doe7_4 = crate::Reg<doe7_4::Doe7_4Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[7:4\\]
bits."]
pub mod doe7_4;
#[doc = "DOE11_8 (rw) register accessor: Alias register for byte access to DOE31_0\\[11:8\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe11_8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe11_8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe11_8`]
module"]
#[doc(alias = "DOE11_8")]
pub type Doe11_8 = crate::Reg<doe11_8::Doe11_8Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[11:8\\]
bits."]
pub mod doe11_8;
#[doc = "DOE15_12 (rw) register accessor: Alias register for byte access to DOE31_0\\[15:12\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe15_12::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe15_12::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe15_12`]
module"]
#[doc(alias = "DOE15_12")]
pub type Doe15_12 = crate::Reg<doe15_12::Doe15_12Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[15:12\\]
bits."]
pub mod doe15_12;
#[doc = "DOE19_16 (rw) register accessor: Alias register for byte access to DOE31_0\\[19:16\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe19_16::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe19_16::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe19_16`]
module"]
#[doc(alias = "DOE19_16")]
pub type Doe19_16 = crate::Reg<doe19_16::Doe19_16Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[19:16\\]
bits."]
pub mod doe19_16;
#[doc = "DOE23_20 (rw) register accessor: Alias register for byte access to DOE31_0\\[23:20\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe23_20::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe23_20::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe23_20`]
module"]
#[doc(alias = "DOE23_20")]
pub type Doe23_20 = crate::Reg<doe23_20::Doe23_20Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[23:20\\]
bits."]
pub mod doe23_20;
#[doc = "DOE27_24 (rw) register accessor: Alias register for byte access to DOE31_0\\[24:27\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe27_24::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe27_24::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe27_24`]
module"]
#[doc(alias = "DOE27_24")]
pub type Doe27_24 = crate::Reg<doe27_24::Doe27_24Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[24:27\\]
bits."]
pub mod doe27_24;
#[doc = "DOE31_28 (rw) register accessor: Alias register for byte access to DOE31_0\\[31:28\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe31_28::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe31_28::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe31_28`]
module"]
#[doc(alias = "DOE31_28")]
pub type Doe31_28 = crate::Reg<doe31_28::Doe31_28Spec>;
#[doc = "Alias register for byte access to DOE31_0\\[31:28\\]
bits."]
pub mod doe31_28;
#[doc = "DOE31_0 (rw) register accessor: Data output enable for DIO 31 to 0 pins.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe31_0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe31_0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doe31_0`]
module"]
#[doc(alias = "DOE31_0")]
pub type Doe31_0 = crate::Reg<doe31_0::Doe31_0Spec>;
#[doc = "Data output enable for DIO 31 to 0 pins."]
pub mod doe31_0;
#[doc = "DOESET31_0 (w) register accessor: Alias regiser to set the corresponding bits of DOE31_0 register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doeset31_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doeset31_0`]
module"]
#[doc(alias = "DOESET31_0")]
pub type Doeset31_0 = crate::Reg<doeset31_0::Doeset31_0Spec>;
#[doc = "Alias regiser to set the corresponding bits of DOE31_0 register."]
pub mod doeset31_0;
#[doc = "DOECLR31_0 (w) register accessor: Alias regiser to clear the corresponding bits of DOE31_0 register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doeclr31_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doeclr31_0`]
module"]
#[doc(alias = "DOECLR31_0")]
pub type Doeclr31_0 = crate::Reg<doeclr31_0::Doeclr31_0Spec>;
#[doc = "Alias regiser to clear the corresponding bits of DOE31_0 register."]
pub mod doeclr31_0;
#[doc = "DOETGL31_0 (w) register accessor: Alias regiser to toggle the corresponding bits of DOE31_0 register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doetgl31_0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@doetgl31_0`]
module"]
#[doc(alias = "DOETGL31_0")]
pub type Doetgl31_0 = crate::Reg<doetgl31_0::Doetgl31_0Spec>;
#[doc = "Alias regiser to toggle the corresponding bits of DOE31_0 register."]
pub mod doetgl31_0;
#[doc = "DIN3_0 (r) register accessor: Alias register for byte access to DIN31_0\\[3:0\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din3_0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din3_0`]
module"]
#[doc(alias = "DIN3_0")]
pub type Din3_0 = crate::Reg<din3_0::Din3_0Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[3:0\\]
bits."]
pub mod din3_0;
#[doc = "DIN7_4 (r) register accessor: Alias register for byte access to DIN31_0\\[7:4\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din7_4::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din7_4`]
module"]
#[doc(alias = "DIN7_4")]
pub type Din7_4 = crate::Reg<din7_4::Din7_4Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[7:4\\]
bits."]
pub mod din7_4;
#[doc = "DIN11_8 (r) register accessor: Alias register for byte access to DIN31_0\\[11:8\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din11_8::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din11_8`]
module"]
#[doc(alias = "DIN11_8")]
pub type Din11_8 = crate::Reg<din11_8::Din11_8Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[11:8\\]
bits."]
pub mod din11_8;
#[doc = "DIN15_12 (r) register accessor: Alias register for byte access to DIN31_0\\[15:12\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din15_12::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din15_12`]
module"]
#[doc(alias = "DIN15_12")]
pub type Din15_12 = crate::Reg<din15_12::Din15_12Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[15:12\\]
bits."]
pub mod din15_12;
#[doc = "DIN19_16 (r) register accessor: Alias register for byte access to DIN31_0\\[19:16\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din19_16::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din19_16`]
module"]
#[doc(alias = "DIN19_16")]
pub type Din19_16 = crate::Reg<din19_16::Din19_16Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[19:16\\]
bits."]
pub mod din19_16;
#[doc = "DIN23_20 (r) register accessor: Alias register for byte access to DIN31_0\\[23:20\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din23_20::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din23_20`]
module"]
#[doc(alias = "DIN23_20")]
pub type Din23_20 = crate::Reg<din23_20::Din23_20Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[23:20\\]
bits."]
pub mod din23_20;
#[doc = "DIN27_24 (r) register accessor: Alias register for byte access to DIN31_0\\[24:27\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din27_24::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din27_24`]
module"]
#[doc(alias = "DIN27_24")]
pub type Din27_24 = crate::Reg<din27_24::Din27_24Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[24:27\\]
bits."]
pub mod din27_24;
#[doc = "DIN31_28 (r) register accessor: Alias register for byte access to DIN31_0\\[31:28\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din31_28::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din31_28`]
module"]
#[doc(alias = "DIN31_28")]
pub type Din31_28 = crate::Reg<din31_28::Din31_28Spec>;
#[doc = "Alias register for byte access to DIN31_0\\[31:28\\]
bits."]
pub mod din31_28;
#[doc = "DIN31_0 (r) register accessor: Data input from DIO 31 to 0 pins.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din31_0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@din31_0`]
module"]
#[doc(alias = "DIN31_0")]
pub type Din31_0 = crate::Reg<din31_0::Din31_0Spec>;
#[doc = "Data input from DIO 31 to 0 pins."]
pub mod din31_0;
#[doc = "EVTCFG (rw) register accessor: Event configuration 0. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtcfg`]
module"]
#[doc(alias = "EVTCFG")]
pub type Evtcfg = crate::Reg<evtcfg::EvtcfgSpec>;
#[doc = "Event configuration 0. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event."]
pub mod evtcfg;
#[doc = "EVTCFG1 (rw) register accessor: Event configuration 1. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtcfg1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtcfg1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtcfg1`]
module"]
#[doc(alias = "EVTCFG1")]
pub type Evtcfg1 = crate::Reg<evtcfg1::Evtcfg1Spec>;
#[doc = "Event configuration 1. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event."]
pub mod evtcfg1;
