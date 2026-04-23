#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved_0_mb: [u8; 0x04],
    _reserved1: [u8; 0x03fc],
    _reserved_1_mb: [u8; 0x04],
    _reserved2: [u8; 0x39fc],
    aicpol: Aicpol,
    aictype: Aictype,
    aicen: Aicen,
    _reserved_5_aicrsta: [u8; 0x04],
    _reserved_6_aicack: [u8; 0x04],
    aicenclr: Aicenclr,
    aicopt: Aicopt,
    aicver: Aicver,
    _reserved10: [u8; 0xe0],
    _reserved_10_mbctl: [u8; 0x04],
    _reserved_11_mbrst: [u8; 0x04],
    mblnkid: Mblnkid,
    mboutid: Mboutid,
    mblckout: Mblckout,
    _reserved15: [u8; 0xcc],
    modsta: Modsta,
    _reserved16: [u8; 0x10],
    options2: Options2,
    options: Options,
    version: Version,
}
impl RegisterBlock {
    #[doc = "0x00 - Output Mailbox 1"]
    #[inline(always)]
    pub const fn mb1out(&self) -> &Mb1out {
        unsafe { &*(self as *const Self).cast::<u8>().add(0).cast() }
    }
    #[doc = "0x00 - Input Mailbox 1"]
    #[inline(always)]
    pub const fn mb1in(&self) -> &Mb1in {
        unsafe { &*(self as *const Self).cast::<u8>().add(0).cast() }
    }
    #[doc = "0x400 - Output Mailbox 2"]
    #[inline(always)]
    pub const fn mb2out(&self) -> &Mb2out {
        unsafe { &*(self as *const Self).cast::<u8>().add(1024).cast() }
    }
    #[doc = "0x400 - Input Mailbox 2"]
    #[inline(always)]
    pub const fn mb2in(&self) -> &Mb2in {
        unsafe { &*(self as *const Self).cast::<u8>().add(1024).cast() }
    }
    #[doc = "0x3e00 - AIC Polarity Control Register"]
    #[inline(always)]
    pub const fn aicpol(&self) -> &Aicpol {
        &self.aicpol
    }
    #[doc = "0x3e04 - AIC Type Control Register"]
    #[inline(always)]
    pub const fn aictype(&self) -> &Aictype {
        &self.aictype
    }
    #[doc = "0x3e08 - AIC Enable Control Register"]
    #[inline(always)]
    pub const fn aicen(&self) -> &Aicen {
        &self.aicen
    }
    #[doc = "0x3e0c - AIC Enable Set Registers"]
    #[inline(always)]
    pub const fn aicenset(&self) -> &Aicenset {
        unsafe { &*(self as *const Self).cast::<u8>().add(15884).cast() }
    }
    #[doc = "0x3e0c - AIC Raw Source Status Register"]
    #[inline(always)]
    pub const fn aicrsta(&self) -> &Aicrsta {
        unsafe { &*(self as *const Self).cast::<u8>().add(15884).cast() }
    }
    #[doc = "0x3e10 - AIC Acknowledge Register"]
    #[inline(always)]
    pub const fn aicack(&self) -> &Aicack {
        unsafe { &*(self as *const Self).cast::<u8>().add(15888).cast() }
    }
    #[doc = "0x3e10 - AIC Enabled Status Register"]
    #[inline(always)]
    pub const fn aicensta(&self) -> &Aicensta {
        unsafe { &*(self as *const Self).cast::<u8>().add(15888).cast() }
    }
    #[doc = "0x3e14 - AIC Enable Clear Register"]
    #[inline(always)]
    pub const fn aicenclr(&self) -> &Aicenclr {
        &self.aicenclr
    }
    #[doc = "0x3e18 - AIC Options Register"]
    #[inline(always)]
    pub const fn aicopt(&self) -> &Aicopt {
        &self.aicopt
    }
    #[doc = "0x3e1c - AIC Version Register"]
    #[inline(always)]
    pub const fn aicver(&self) -> &Aicver {
        &self.aicver
    }
    #[doc = "0x3f00 - Mailbox Control Register"]
    #[inline(always)]
    pub const fn mbctl(&self) -> &Mbctl {
        unsafe { &*(self as *const Self).cast::<u8>().add(16128).cast() }
    }
    #[doc = "0x3f00 - Mailbox Status Register"]
    #[inline(always)]
    pub const fn mbsta(&self) -> &Mbsta {
        unsafe { &*(self as *const Self).cast::<u8>().add(16128).cast() }
    }
    #[doc = "0x3f04 - Mailbox Reset Register. Only Master Host can write into this register"]
    #[inline(always)]
    pub const fn mbrst(&self) -> &Mbrst {
        unsafe { &*(self as *const Self).cast::<u8>().add(16132).cast() }
    }
    #[doc = "0x3f04 - Raw Mailbox Status Register"]
    #[inline(always)]
    pub const fn mbrsta(&self) -> &Mbrsta {
        unsafe { &*(self as *const Self).cast::<u8>().add(16132).cast() }
    }
    #[doc = "0x3f08 - Mailbox Status - linked Host IDs Register"]
    #[inline(always)]
    pub const fn mblnkid(&self) -> &Mblnkid {
        &self.mblnkid
    }
    #[doc = "0x3f0c - Mailbox Status - output Host IDs Register"]
    #[inline(always)]
    pub const fn mboutid(&self) -> &Mboutid {
        &self.mboutid
    }
    #[doc = "0x3f10 - Host or Mailbox lockout control Register"]
    #[inline(always)]
    pub const fn mblckout(&self) -> &Mblckout {
        &self.mblckout
    }
    #[doc = "0x3fe0 - Module Status Register"]
    #[inline(always)]
    pub const fn modsta(&self) -> &Modsta {
        &self.modsta
    }
    #[doc = "0x3ff4 - Configured options(2)"]
    #[inline(always)]
    pub const fn options2(&self) -> &Options2 {
        &self.options2
    }
    #[doc = "0x3ff8 - Configured options(1)"]
    #[inline(always)]
    pub const fn options(&self) -> &Options {
        &self.options
    }
    #[doc = "0x3ffc - Version register"]
    #[inline(always)]
    pub const fn version(&self) -> &Version {
        &self.version
    }
}
#[doc = "MB1IN (r) register accessor: Input Mailbox 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mb1in::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mb1in`]
module"]
#[doc(alias = "MB1IN")]
pub type Mb1in = crate::Reg<mb1in::Mb1inSpec>;
#[doc = "Input Mailbox 1"]
pub mod mb1in;
#[doc = "MB1OUT (w) register accessor: Output Mailbox 1\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mb1out::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mb1out`]
module"]
#[doc(alias = "MB1OUT")]
pub type Mb1out = crate::Reg<mb1out::Mb1outSpec>;
#[doc = "Output Mailbox 1"]
pub mod mb1out;
#[doc = "MB2IN (r) register accessor: Input Mailbox 2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mb2in::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mb2in`]
module"]
#[doc(alias = "MB2IN")]
pub type Mb2in = crate::Reg<mb2in::Mb2inSpec>;
#[doc = "Input Mailbox 2"]
pub mod mb2in;
#[doc = "MB2OUT (w) register accessor: Output Mailbox 2\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mb2out::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mb2out`]
module"]
#[doc(alias = "MB2OUT")]
pub type Mb2out = crate::Reg<mb2out::Mb2outSpec>;
#[doc = "Output Mailbox 2"]
pub mod mb2out;
#[doc = "AICPOL (rw) register accessor: AIC Polarity Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicpol::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicpol::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicpol`]
module"]
#[doc(alias = "AICPOL")]
pub type Aicpol = crate::Reg<aicpol::AicpolSpec>;
#[doc = "AIC Polarity Control Register"]
pub mod aicpol;
#[doc = "AICTYPE (rw) register accessor: AIC Type Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aictype::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aictype::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aictype`]
module"]
#[doc(alias = "AICTYPE")]
pub type Aictype = crate::Reg<aictype::AictypeSpec>;
#[doc = "AIC Type Control Register"]
pub mod aictype;
#[doc = "AICEN (rw) register accessor: AIC Enable Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicen::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicen::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicen`]
module"]
#[doc(alias = "AICEN")]
pub type Aicen = crate::Reg<aicen::AicenSpec>;
#[doc = "AIC Enable Control Register"]
pub mod aicen;
#[doc = "AICRSTA (r) register accessor: AIC Raw Source Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicrsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicrsta`]
module"]
#[doc(alias = "AICRSTA")]
pub type Aicrsta = crate::Reg<aicrsta::AicrstaSpec>;
#[doc = "AIC Raw Source Status Register"]
pub mod aicrsta;
#[doc = "AICENSET (w) register accessor: AIC Enable Set Registers\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicenset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicenset`]
module"]
#[doc(alias = "AICENSET")]
pub type Aicenset = crate::Reg<aicenset::AicensetSpec>;
#[doc = "AIC Enable Set Registers"]
pub mod aicenset;
#[doc = "AICENSTA (r) register accessor: AIC Enabled Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicensta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicensta`]
module"]
#[doc(alias = "AICENSTA")]
pub type Aicensta = crate::Reg<aicensta::AicenstaSpec>;
#[doc = "AIC Enabled Status Register"]
pub mod aicensta;
#[doc = "AICACK (w) register accessor: AIC Acknowledge Register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicack::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicack`]
module"]
#[doc(alias = "AICACK")]
pub type Aicack = crate::Reg<aicack::AicackSpec>;
#[doc = "AIC Acknowledge Register"]
pub mod aicack;
#[doc = "AICENCLR (w) register accessor: AIC Enable Clear Register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicenclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicenclr`]
module"]
#[doc(alias = "AICENCLR")]
pub type Aicenclr = crate::Reg<aicenclr::AicenclrSpec>;
#[doc = "AIC Enable Clear Register"]
pub mod aicenclr;
#[doc = "AICOPT (r) register accessor: AIC Options Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicopt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicopt`]
module"]
#[doc(alias = "AICOPT")]
pub type Aicopt = crate::Reg<aicopt::AicoptSpec>;
#[doc = "AIC Options Register"]
pub mod aicopt;
#[doc = "AICVER (r) register accessor: AIC Version Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicver::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aicver`]
module"]
#[doc(alias = "AICVER")]
pub type Aicver = crate::Reg<aicver::AicverSpec>;
#[doc = "AIC Version Register"]
pub mod aicver;
#[doc = "MBSTA (r) register accessor: Mailbox Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mbsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mbsta`]
module"]
#[doc(alias = "MBSTA")]
pub type Mbsta = crate::Reg<mbsta::MbstaSpec>;
#[doc = "Mailbox Status Register"]
pub mod mbsta;
#[doc = "MBCTL (w) register accessor: Mailbox Control Register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mbctl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mbctl`]
module"]
#[doc(alias = "MBCTL")]
pub type Mbctl = crate::Reg<mbctl::MbctlSpec>;
#[doc = "Mailbox Control Register"]
pub mod mbctl;
#[doc = "MBRSTA (r) register accessor: Raw Mailbox Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mbrsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mbrsta`]
module"]
#[doc(alias = "MBRSTA")]
pub type Mbrsta = crate::Reg<mbrsta::MbrstaSpec>;
#[doc = "Raw Mailbox Status Register"]
pub mod mbrsta;
#[doc = "MBRST (w) register accessor: Mailbox Reset Register. Only Master Host can write into this register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mbrst::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mbrst`]
module"]
#[doc(alias = "MBRST")]
pub type Mbrst = crate::Reg<mbrst::MbrstSpec>;
#[doc = "Mailbox Reset Register. Only Master Host can write into this register"]
pub mod mbrst;
#[doc = "MBLNKID (r) register accessor: Mailbox Status - linked Host IDs Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mblnkid::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mblnkid`]
module"]
#[doc(alias = "MBLNKID")]
pub type Mblnkid = crate::Reg<mblnkid::MblnkidSpec>;
#[doc = "Mailbox Status - linked Host IDs Register"]
pub mod mblnkid;
#[doc = "MBOUTID (r) register accessor: Mailbox Status - output Host IDs Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mboutid::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mboutid`]
module"]
#[doc(alias = "MBOUTID")]
pub type Mboutid = crate::Reg<mboutid::MboutidSpec>;
#[doc = "Mailbox Status - output Host IDs Register"]
pub mod mboutid;
#[doc = "MBLCKOUT (rw) register accessor: Host or Mailbox lockout control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mblckout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mblckout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mblckout`]
module"]
#[doc(alias = "MBLCKOUT")]
pub type Mblckout = crate::Reg<mblckout::MblckoutSpec>;
#[doc = "Host or Mailbox lockout control Register"]
pub mod mblckout;
#[doc = "MODSTA (rw) register accessor: Module Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modsta`]
module"]
#[doc(alias = "MODSTA")]
pub type Modsta = crate::Reg<modsta::ModstaSpec>;
#[doc = "Module Status Register"]
pub mod modsta;
#[doc = "OPTIONS2 (r) register accessor: Configured options(2)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`options2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@options2`]
module"]
#[doc(alias = "OPTIONS2")]
pub type Options2 = crate::Reg<options2::Options2Spec>;
#[doc = "Configured options(2)"]
pub mod options2;
#[doc = "OPTIONS (r) register accessor: Configured options(1)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`options::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@options`]
module"]
#[doc(alias = "OPTIONS")]
pub type Options = crate::Reg<options::OptionsSpec>;
#[doc = "Configured options(1)"]
pub mod options;
#[doc = "VERSION (r) register accessor: Version register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`version::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@version`]
module"]
#[doc(alias = "VERSION")]
pub type Version = crate::Reg<version::VersionSpec>;
#[doc = "Version register"]
pub mod version;
