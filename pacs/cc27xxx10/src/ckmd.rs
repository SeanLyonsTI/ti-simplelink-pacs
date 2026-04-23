#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    _reserved1: [u8; 0x40],
    imask: Imask,
    ris: Ris,
    mis: Mis,
    iset: Iset,
    iclr: Iclr,
    imset: Imset,
    imclr: Imclr,
    _reserved8: [u8; 0x20],
    hfoscctl: Hfoscctl,
    hfxtctl: Hfxtctl,
    _reserved10: [u8; 0x04],
    lfoscctl: Lfoscctl,
    lfxtctl: Lfxtctl,
    lfqualctl: Lfqualctl,
    lfincctl: Lfincctl,
    lfincovr: Lfincovr,
    ampadcctl: Ampadcctl,
    hftrackctl: Hftrackctl,
    ldoctl: Ldoctl,
    nabiasctl: Nabiasctl,
    lfmonctl: Lfmonctl,
    lfincctl2: Lfincctl2,
    _reserved21: [u8; 0x08],
    lfclksel: Lfclksel,
    tdcclksel: Tdcclksel,
    adcclksel: Adcclksel,
    _reserved24: [u8; 0x14],
    lfclkstat: Lfclkstat,
    hfxtstat: Hfxtstat,
    ampadcstat: Ampadcstat,
    trackstat: Trackstat,
    ampstat: Ampstat,
    lfclkstat2: Lfclkstat2,
    _reserved30: [u8; 0x08],
    atbctl0: Atbctl0,
    atbctl1: Atbctl1,
    dtbctl: Dtbctl,
    dtbctl2: Dtbctl2,
    trim0: Trim0,
    trim1: Trim1,
    hfxtinit: Hfxtinit,
    hfxttarg: Hfxttarg,
    hfxtdyn: Hfxtdyn,
    ampcfg0: Ampcfg0,
    ampcfg1: Ampcfg1,
    loopcfg: Loopcfg,
    loopcfg1: Loopcfg1,
    _reserved43: [u8; 0x0c],
    afoscctl: Afoscctl,
    aftrackctl: Aftrackctl,
    bandgapctl: Bandgapctl,
    _reserved46: [u8; 0x04],
    afclksel: Afclksel,
    canclksel: Canclksel,
    _reserved48: [u8; 0x08],
    trackstataf: Trackstataf,
    trackstataf1: Trackstataf1,
    trackstataf2: Trackstataf2,
    _reserved51: [u8; 0x04],
    loopcfgaf: Loopcfgaf,
    _reserved52: [u8; 0x8c],
    ctl: Ctl,
    stat: Stat,
    result: Result,
    satcfg: Satcfg,
    trigsrc: Trigsrc,
    trigcnt: Trigcnt,
    trigcntload: Trigcntload,
    trigcntcfg: Trigcntcfg,
    prectl: Prectl,
    precntr: Precntr,
    _reserved62: [u8; 0xd8],
    cnt: Cnt,
    test: Test,
    lock: Lock,
}
impl RegisterBlock {
    #[doc = "0x00 - IP Description"]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x44 - Interrupt mask. This register selects interrupt sources which are allowed to pass from RIS to MIS when the corresponding bit-fields are set to 1."]
    #[inline(always)]
    pub const fn imask(&self) -> &Imask {
        &self.imask
    }
    #[doc = "0x48 - Raw interrupt flag register"]
    #[inline(always)]
    pub const fn ris(&self) -> &Ris {
        &self.ris
    }
    #[doc = "0x4c - Masked interrupt flag register"]
    #[inline(always)]
    pub const fn mis(&self) -> &Mis {
        &self.mis
    }
    #[doc = "0x50 - Interrupt flag set register"]
    #[inline(always)]
    pub const fn iset(&self) -> &Iset {
        &self.iset
    }
    #[doc = "0x54 - Interrupt flag clear register"]
    #[inline(always)]
    pub const fn iclr(&self) -> &Iclr {
        &self.iclr
    }
    #[doc = "0x58 - Interrupt mask set register"]
    #[inline(always)]
    pub const fn imset(&self) -> &Imset {
        &self.imset
    }
    #[doc = "0x5c - Interrupt mask clear register. Writing a 1 to a bit in this register will clear the corresponding IMASK bit."]
    #[inline(always)]
    pub const fn imclr(&self) -> &Imclr {
        &self.imclr
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn hfoscctl(&self) -> &Hfoscctl {
        &self.hfoscctl
    }
    #[doc = "0x84 - High frequency crystal control"]
    #[inline(always)]
    pub const fn hfxtctl(&self) -> &Hfxtctl {
        &self.hfxtctl
    }
    #[doc = "0x8c - Low frequency oscillator control"]
    #[inline(always)]
    pub const fn lfoscctl(&self) -> &Lfoscctl {
        &self.lfoscctl
    }
    #[doc = "0x90 - Low frequency crystal control"]
    #[inline(always)]
    pub const fn lfxtctl(&self) -> &Lfxtctl {
        &self.lfxtctl
    }
    #[doc = "0x94 - Low frequency clock qualification control"]
    #[inline(always)]
    pub const fn lfqualctl(&self) -> &Lfqualctl {
        &self.lfqualctl
    }
    #[doc = "0x98 - Low frequency time increment control"]
    #[inline(always)]
    pub const fn lfincctl(&self) -> &Lfincctl {
        &self.lfincctl
    }
    #[doc = "0x9c - Low frequency time increment override control"]
    #[inline(always)]
    pub const fn lfincovr(&self) -> &Lfincovr {
        &self.lfincovr
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ampadcctl(&self) -> &Ampadcctl {
        &self.ampadcctl
    }
    #[doc = "0xa4 - High frequency tracking loop control"]
    #[inline(always)]
    pub const fn hftrackctl(&self) -> &Hftrackctl {
        &self.hftrackctl
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ldoctl(&self) -> &Ldoctl {
        &self.ldoctl
    }
    #[doc = "0xac - Nanoamp-bias control"]
    #[inline(always)]
    pub const fn nabiasctl(&self) -> &Nabiasctl {
        &self.nabiasctl
    }
    #[doc = "0xb0 - Low-frequency clock-monitor control"]
    #[inline(always)]
    pub const fn lfmonctl(&self) -> &Lfmonctl {
        &self.lfmonctl
    }
    #[doc = "0xb4 - Low frequency time increment control-2"]
    #[inline(always)]
    pub const fn lfincctl2(&self) -> &Lfincctl2 {
        &self.lfincctl2
    }
    #[doc = "0xc0 - Low frequency clock selection"]
    #[inline(always)]
    pub const fn lfclksel(&self) -> &Lfclksel {
        &self.lfclksel
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdcclksel(&self) -> &Tdcclksel {
        &self.tdcclksel
    }
    #[doc = "0xc8 - ADC clock selection"]
    #[inline(always)]
    pub const fn adcclksel(&self) -> &Adcclksel {
        &self.adcclksel
    }
    #[doc = "0xe0 - Low-frequency clock status"]
    #[inline(always)]
    pub const fn lfclkstat(&self) -> &Lfclkstat {
        &self.lfclkstat
    }
    #[doc = "0xe4 - HFXT status information"]
    #[inline(always)]
    pub const fn hfxtstat(&self) -> &Hfxtstat {
        &self.hfxtstat
    }
    #[doc = "0xe8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ampadcstat(&self) -> &Ampadcstat {
        &self.ampadcstat
    }
    #[doc = "0xec - HF tracking loop status information"]
    #[inline(always)]
    pub const fn trackstat(&self) -> &Trackstat {
        &self.trackstat
    }
    #[doc = "0xf0 - HFXT Amplitude Compensation Status"]
    #[inline(always)]
    pub const fn ampstat(&self) -> &Ampstat {
        &self.ampstat
    }
    #[doc = "0xf4 - Low-frequency clock status-2"]
    #[inline(always)]
    pub const fn lfclkstat2(&self) -> &Lfclkstat2 {
        &self.lfclkstat2
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn atbctl0(&self) -> &Atbctl0 {
        &self.atbctl0
    }
    #[doc = "0x104 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn atbctl1(&self) -> &Atbctl1 {
        &self.atbctl1
    }
    #[doc = "0x108 - Digital test bus mux control"]
    #[inline(always)]
    pub const fn dtbctl(&self) -> &Dtbctl {
        &self.dtbctl
    }
    #[doc = "0x10c - Digital test bus mux control"]
    #[inline(always)]
    pub const fn dtbctl2(&self) -> &Dtbctl2 {
        &self.dtbctl2
    }
    #[doc = "0x110 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trim0(&self) -> &Trim0 {
        &self.trim0
    }
    #[doc = "0x114 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trim1(&self) -> &Trim1 {
        &self.trim1
    }
    #[doc = "0x118 - Initial values for HFXT ramping"]
    #[inline(always)]
    pub const fn hfxtinit(&self) -> &Hfxtinit {
        &self.hfxtinit
    }
    #[doc = "0x11c - Target values for HFXT ramping"]
    #[inline(always)]
    pub const fn hfxttarg(&self) -> &Hfxttarg {
        &self.hfxttarg
    }
    #[doc = "0x120 - Alternative target values for HFXT configuration Software can change these values to dynamically transition the HFXT configuration while HFXT is running. Set SEL to select the alternative set of target values."]
    #[inline(always)]
    pub const fn hfxtdyn(&self) -> &Hfxtdyn {
        &self.hfxtdyn
    }
    #[doc = "0x124 - Amplitude Compensation Configuration 0"]
    #[inline(always)]
    pub const fn ampcfg0(&self) -> &Ampcfg0 {
        &self.ampcfg0
    }
    #[doc = "0x128 - Amplitude Compensation Configuration 1"]
    #[inline(always)]
    pub const fn ampcfg1(&self) -> &Ampcfg1 {
        &self.ampcfg1
    }
    #[doc = "0x12c - Configuration Register for the Tracking Loop"]
    #[inline(always)]
    pub const fn loopcfg(&self) -> &Loopcfg {
        &self.loopcfg
    }
    #[doc = "0x130 - Configuration Register for underclocking HFOSC"]
    #[inline(always)]
    pub const fn loopcfg1(&self) -> &Loopcfg1 {
        &self.loopcfg1
    }
    #[doc = "0x140 - Audio frequency oscillator control"]
    #[inline(always)]
    pub const fn afoscctl(&self) -> &Afoscctl {
        &self.afoscctl
    }
    #[doc = "0x144 - Audio frequency tracking loop control"]
    #[inline(always)]
    pub const fn aftrackctl(&self) -> &Aftrackctl {
        &self.aftrackctl
    }
    #[doc = "0x148 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn bandgapctl(&self) -> &Bandgapctl {
        &self.bandgapctl
    }
    #[doc = "0x150 - Audio clock selection"]
    #[inline(always)]
    pub const fn afclksel(&self) -> &Afclksel {
        &self.afclksel
    }
    #[doc = "0x154 - CAN clock selection"]
    #[inline(always)]
    pub const fn canclksel(&self) -> &Canclksel {
        &self.canclksel
    }
    #[doc = "0x160 - AF tracking loop status information"]
    #[inline(always)]
    pub const fn trackstataf(&self) -> &Trackstataf {
        &self.trackstataf
    }
    #[doc = "0x164 - AF tracking loop status information"]
    #[inline(always)]
    pub const fn trackstataf1(&self) -> &Trackstataf1 {
        &self.trackstataf1
    }
    #[doc = "0x168 - AF tracking loop status information"]
    #[inline(always)]
    pub const fn trackstataf2(&self) -> &Trackstataf2 {
        &self.trackstataf2
    }
    #[doc = "0x170 - Configuration Register for the Audio frequency Tracking Loop"]
    #[inline(always)]
    pub const fn loopcfgaf(&self) -> &Loopcfgaf {
        &self.loopcfgaf
    }
    #[doc = "0x200 - Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x204 - Status"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x208 - Result Result of last TDC conversion."]
    #[inline(always)]
    pub const fn result(&self) -> &Result {
        &self.result
    }
    #[doc = "0x20c - Saturation Configuration"]
    #[inline(always)]
    pub const fn satcfg(&self) -> &Satcfg {
        &self.satcfg
    }
    #[doc = "0x210 - Trigger Source Select source and polarity for TDC start and stop events. See the Technical Reference Manual for event timing requirements."]
    #[inline(always)]
    pub const fn trigsrc(&self) -> &Trigsrc {
        &self.trigsrc
    }
    #[doc = "0x214 - Trigger Counter Stop-counter control and status."]
    #[inline(always)]
    pub const fn trigcnt(&self) -> &Trigcnt {
        &self.trigcnt
    }
    #[doc = "0x218 - Trigger Counter Load Stop-counter load."]
    #[inline(always)]
    pub const fn trigcntload(&self) -> &Trigcntload {
        &self.trigcntload
    }
    #[doc = "0x21c - Trigger Counter Configuration Stop-counter configuration."]
    #[inline(always)]
    pub const fn trigcntcfg(&self) -> &Trigcntcfg {
        &self.trigcntcfg
    }
    #[doc = "0x220 - Prescaler Control The prescaler can be used to count events that are faster than the bus rate. It can be used to: - count pulses on a specified event from the asynchronous event bus. - prescale a specified event from the asynchronous event bus. To use the prescaler output as an event source in TDC measurements you must set both TRIGSRC.START_SRC and TRIGSRC.STOP_SRC to TDC_PRE. It is recommended to use the prescaler when the signal frequency to measure exceeds 1/10th of the bus rate."]
    #[inline(always)]
    pub const fn prectl(&self) -> &Prectl {
        &self.prectl
    }
    #[doc = "0x224 - Prescaler Counter"]
    #[inline(always)]
    pub const fn precntr(&self) -> &Precntr {
        &self.precntr
    }
    #[doc = "0x300 - WDT counter value register"]
    #[inline(always)]
    pub const fn cnt(&self) -> &Cnt {
        &self.cnt
    }
    #[doc = "0x304 - WDT test mode register"]
    #[inline(always)]
    pub const fn test(&self) -> &Test {
        &self.test
    }
    #[doc = "0x308 - WDT lock register"]
    #[inline(always)]
    pub const fn lock(&self) -> &Lock {
        &self.lock
    }
}
#[doc = "DESC (r) register accessor: IP Description\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "IP Description"]
pub mod desc;
#[doc = "IMASK (rw) register accessor: Interrupt mask. This register selects interrupt sources which are allowed to pass from RIS to MIS when the corresponding bit-fields are set to 1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imask`]
module"]
#[doc(alias = "IMASK")]
pub type Imask = crate::Reg<imask::ImaskSpec>;
#[doc = "Interrupt mask. This register selects interrupt sources which are allowed to pass from RIS to MIS when the corresponding bit-fields are set to 1."]
pub mod imask;
#[doc = "RIS (r) register accessor: Raw interrupt flag register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ris::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ris`]
module"]
#[doc(alias = "RIS")]
pub type Ris = crate::Reg<ris::RisSpec>;
#[doc = "Raw interrupt flag register"]
pub mod ris;
#[doc = "MIS (r) register accessor: Masked interrupt flag register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mis::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mis`]
module"]
#[doc(alias = "MIS")]
pub type Mis = crate::Reg<mis::MisSpec>;
#[doc = "Masked interrupt flag register"]
pub mod mis;
#[doc = "ISET (w) register accessor: Interrupt flag set register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iset`]
module"]
#[doc(alias = "ISET")]
pub type Iset = crate::Reg<iset::IsetSpec>;
#[doc = "Interrupt flag set register"]
pub mod iset;
#[doc = "ICLR (w) register accessor: Interrupt flag clear register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iclr`]
module"]
#[doc(alias = "ICLR")]
pub type Iclr = crate::Reg<iclr::IclrSpec>;
#[doc = "Interrupt flag clear register"]
pub mod iclr;
#[doc = "IMSET (w) register accessor: Interrupt mask set register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imset`]
module"]
#[doc(alias = "IMSET")]
pub type Imset = crate::Reg<imset::ImsetSpec>;
#[doc = "Interrupt mask set register"]
pub mod imset;
#[doc = "IMCLR (w) register accessor: Interrupt mask clear register. Writing a 1 to a bit in this register will clear the corresponding IMASK bit.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imclr`]
module"]
#[doc(alias = "IMCLR")]
pub type Imclr = crate::Reg<imclr::ImclrSpec>;
#[doc = "Interrupt mask clear register. Writing a 1 to a bit in this register will clear the corresponding IMASK bit."]
pub mod imclr;
#[doc = "HFOSCCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfoscctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfoscctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfoscctl`]
module"]
#[doc(alias = "HFOSCCTL")]
pub type Hfoscctl = crate::Reg<hfoscctl::HfoscctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod hfoscctl;
#[doc = "HFXTCTL (rw) register accessor: High frequency crystal control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxtctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfxtctl`]
module"]
#[doc(alias = "HFXTCTL")]
pub type Hfxtctl = crate::Reg<hfxtctl::HfxtctlSpec>;
#[doc = "High frequency crystal control"]
pub mod hfxtctl;
#[doc = "LFOSCCTL (rw) register accessor: Low frequency oscillator control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfoscctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfoscctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfoscctl`]
module"]
#[doc(alias = "LFOSCCTL")]
pub type Lfoscctl = crate::Reg<lfoscctl::LfoscctlSpec>;
#[doc = "Low frequency oscillator control"]
pub mod lfoscctl;
#[doc = "LFXTCTL (rw) register accessor: Low frequency crystal control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfxtctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfxtctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfxtctl`]
module"]
#[doc(alias = "LFXTCTL")]
pub type Lfxtctl = crate::Reg<lfxtctl::LfxtctlSpec>;
#[doc = "Low frequency crystal control"]
pub mod lfxtctl;
#[doc = "LFQUALCTL (rw) register accessor: Low frequency clock qualification control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfqualctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfqualctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfqualctl`]
module"]
#[doc(alias = "LFQUALCTL")]
pub type Lfqualctl = crate::Reg<lfqualctl::LfqualctlSpec>;
#[doc = "Low frequency clock qualification control"]
pub mod lfqualctl;
#[doc = "LFINCCTL (rw) register accessor: Low frequency time increment control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfincctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfincctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfincctl`]
module"]
#[doc(alias = "LFINCCTL")]
pub type Lfincctl = crate::Reg<lfincctl::LfincctlSpec>;
#[doc = "Low frequency time increment control"]
pub mod lfincctl;
#[doc = "LFINCOVR (rw) register accessor: Low frequency time increment override control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfincovr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfincovr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfincovr`]
module"]
#[doc(alias = "LFINCOVR")]
pub type Lfincovr = crate::Reg<lfincovr::LfincovrSpec>;
#[doc = "Low frequency time increment override control"]
pub mod lfincovr;
#[doc = "AMPADCCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampadcctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ampadcctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ampadcctl`]
module"]
#[doc(alias = "AMPADCCTL")]
pub type Ampadcctl = crate::Reg<ampadcctl::AmpadcctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ampadcctl;
#[doc = "HFTRACKCTL (rw) register accessor: High frequency tracking loop control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hftrackctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hftrackctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hftrackctl`]
module"]
#[doc(alias = "HFTRACKCTL")]
pub type Hftrackctl = crate::Reg<hftrackctl::HftrackctlSpec>;
#[doc = "High frequency tracking loop control"]
pub mod hftrackctl;
#[doc = "LDOCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ldoctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ldoctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ldoctl`]
module"]
#[doc(alias = "LDOCTL")]
pub type Ldoctl = crate::Reg<ldoctl::LdoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ldoctl;
#[doc = "NABIASCTL (rw) register accessor: Nanoamp-bias control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`nabiasctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`nabiasctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nabiasctl`]
module"]
#[doc(alias = "NABIASCTL")]
pub type Nabiasctl = crate::Reg<nabiasctl::NabiasctlSpec>;
#[doc = "Nanoamp-bias control"]
pub mod nabiasctl;
#[doc = "LFMONCTL (rw) register accessor: Low-frequency clock-monitor control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfmonctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfmonctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfmonctl`]
module"]
#[doc(alias = "LFMONCTL")]
pub type Lfmonctl = crate::Reg<lfmonctl::LfmonctlSpec>;
#[doc = "Low-frequency clock-monitor control"]
pub mod lfmonctl;
#[doc = "LFINCCTL2 (rw) register accessor: Low frequency time increment control-2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfincctl2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfincctl2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfincctl2`]
module"]
#[doc(alias = "LFINCCTL2")]
pub type Lfincctl2 = crate::Reg<lfincctl2::Lfincctl2Spec>;
#[doc = "Low frequency time increment control-2"]
pub mod lfincctl2;
#[doc = "LFCLKSEL (rw) register accessor: Low frequency clock selection\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfclksel::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfclksel::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfclksel`]
module"]
#[doc(alias = "LFCLKSEL")]
pub type Lfclksel = crate::Reg<lfclksel::LfclkselSpec>;
#[doc = "Low frequency clock selection"]
pub mod lfclksel;
#[doc = "TDCCLKSEL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcclksel::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcclksel::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdcclksel`]
module"]
#[doc(alias = "TDCCLKSEL")]
pub type Tdcclksel = crate::Reg<tdcclksel::TdcclkselSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdcclksel;
#[doc = "ADCCLKSEL (rw) register accessor: ADC clock selection\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`adcclksel::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`adcclksel::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adcclksel`]
module"]
#[doc(alias = "ADCCLKSEL")]
pub type Adcclksel = crate::Reg<adcclksel::AdcclkselSpec>;
#[doc = "ADC clock selection"]
pub mod adcclksel;
#[doc = "LFCLKSTAT (r) register accessor: Low-frequency clock status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfclkstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfclkstat`]
module"]
#[doc(alias = "LFCLKSTAT")]
pub type Lfclkstat = crate::Reg<lfclkstat::LfclkstatSpec>;
#[doc = "Low-frequency clock status"]
pub mod lfclkstat;
#[doc = "HFXTSTAT (r) register accessor: HFXT status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfxtstat`]
module"]
#[doc(alias = "HFXTSTAT")]
pub type Hfxtstat = crate::Reg<hfxtstat::HfxtstatSpec>;
#[doc = "HFXT status information"]
pub mod hfxtstat;
#[doc = "AMPADCSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampadcstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ampadcstat`]
module"]
#[doc(alias = "AMPADCSTAT")]
pub type Ampadcstat = crate::Reg<ampadcstat::AmpadcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ampadcstat;
#[doc = "TRACKSTAT (rw) register accessor: HF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstat::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trackstat::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trackstat`]
module"]
#[doc(alias = "TRACKSTAT")]
pub type Trackstat = crate::Reg<trackstat::TrackstatSpec>;
#[doc = "HF tracking loop status information"]
pub mod trackstat;
#[doc = "AMPSTAT (r) register accessor: HFXT Amplitude Compensation Status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ampstat`]
module"]
#[doc(alias = "AMPSTAT")]
pub type Ampstat = crate::Reg<ampstat::AmpstatSpec>;
#[doc = "HFXT Amplitude Compensation Status"]
pub mod ampstat;
#[doc = "LFCLKSTAT2 (r) register accessor: Low-frequency clock status-2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfclkstat2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfclkstat2`]
module"]
#[doc(alias = "LFCLKSTAT2")]
pub type Lfclkstat2 = crate::Reg<lfclkstat2::Lfclkstat2Spec>;
#[doc = "Low-frequency clock status-2"]
pub mod lfclkstat2;
#[doc = "ATBCTL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atbctl0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atbctl0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@atbctl0`]
module"]
#[doc(alias = "ATBCTL0")]
pub type Atbctl0 = crate::Reg<atbctl0::Atbctl0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod atbctl0;
#[doc = "ATBCTL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atbctl1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atbctl1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@atbctl1`]
module"]
#[doc(alias = "ATBCTL1")]
pub type Atbctl1 = crate::Reg<atbctl1::Atbctl1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod atbctl1;
#[doc = "DTBCTL (rw) register accessor: Digital test bus mux control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtbctl`]
module"]
#[doc(alias = "DTBCTL")]
pub type Dtbctl = crate::Reg<dtbctl::DtbctlSpec>;
#[doc = "Digital test bus mux control"]
pub mod dtbctl;
#[doc = "DTBCTL2 (rw) register accessor: Digital test bus mux control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbctl2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbctl2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtbctl2`]
module"]
#[doc(alias = "DTBCTL2")]
pub type Dtbctl2 = crate::Reg<dtbctl2::Dtbctl2Spec>;
#[doc = "Digital test bus mux control"]
pub mod dtbctl2;
#[doc = "TRIM0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trim0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trim0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trim0`]
module"]
#[doc(alias = "TRIM0")]
pub type Trim0 = crate::Reg<trim0::Trim0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trim0;
#[doc = "TRIM1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trim1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trim1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trim1`]
module"]
#[doc(alias = "TRIM1")]
pub type Trim1 = crate::Reg<trim1::Trim1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trim1;
#[doc = "HFXTINIT (rw) register accessor: Initial values for HFXT ramping\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtinit::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxtinit::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfxtinit`]
module"]
#[doc(alias = "HFXTINIT")]
pub type Hfxtinit = crate::Reg<hfxtinit::HfxtinitSpec>;
#[doc = "Initial values for HFXT ramping"]
pub mod hfxtinit;
#[doc = "HFXTTARG (rw) register accessor: Target values for HFXT ramping\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxttarg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxttarg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfxttarg`]
module"]
#[doc(alias = "HFXTTARG")]
pub type Hfxttarg = crate::Reg<hfxttarg::HfxttargSpec>;
#[doc = "Target values for HFXT ramping"]
pub mod hfxttarg;
#[doc = "HFXTDYN (rw) register accessor: Alternative target values for HFXT configuration Software can change these values to dynamically transition the HFXT configuration while HFXT is running. Set SEL to select the alternative set of target values.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtdyn::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxtdyn::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfxtdyn`]
module"]
#[doc(alias = "HFXTDYN")]
pub type Hfxtdyn = crate::Reg<hfxtdyn::HfxtdynSpec>;
#[doc = "Alternative target values for HFXT configuration Software can change these values to dynamically transition the HFXT configuration while HFXT is running. Set SEL to select the alternative set of target values."]
pub mod hfxtdyn;
#[doc = "AMPCFG0 (rw) register accessor: Amplitude Compensation Configuration 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampcfg0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ampcfg0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ampcfg0`]
module"]
#[doc(alias = "AMPCFG0")]
pub type Ampcfg0 = crate::Reg<ampcfg0::Ampcfg0Spec>;
#[doc = "Amplitude Compensation Configuration 0"]
pub mod ampcfg0;
#[doc = "AMPCFG1 (rw) register accessor: Amplitude Compensation Configuration 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampcfg1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ampcfg1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ampcfg1`]
module"]
#[doc(alias = "AMPCFG1")]
pub type Ampcfg1 = crate::Reg<ampcfg1::Ampcfg1Spec>;
#[doc = "Amplitude Compensation Configuration 1"]
pub mod ampcfg1;
#[doc = "LOOPCFG (rw) register accessor: Configuration Register for the Tracking Loop\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`loopcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`loopcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@loopcfg`]
module"]
#[doc(alias = "LOOPCFG")]
pub type Loopcfg = crate::Reg<loopcfg::LoopcfgSpec>;
#[doc = "Configuration Register for the Tracking Loop"]
pub mod loopcfg;
#[doc = "LOOPCFG1 (rw) register accessor: Configuration Register for underclocking HFOSC\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`loopcfg1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`loopcfg1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@loopcfg1`]
module"]
#[doc(alias = "LOOPCFG1")]
pub type Loopcfg1 = crate::Reg<loopcfg1::Loopcfg1Spec>;
#[doc = "Configuration Register for underclocking HFOSC"]
pub mod loopcfg1;
#[doc = "AFOSCCTL (rw) register accessor: Audio frequency oscillator control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`afoscctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`afoscctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@afoscctl`]
module"]
#[doc(alias = "AFOSCCTL")]
pub type Afoscctl = crate::Reg<afoscctl::AfoscctlSpec>;
#[doc = "Audio frequency oscillator control"]
pub mod afoscctl;
#[doc = "AFTRACKCTL (rw) register accessor: Audio frequency tracking loop control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aftrackctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aftrackctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aftrackctl`]
module"]
#[doc(alias = "AFTRACKCTL")]
pub type Aftrackctl = crate::Reg<aftrackctl::AftrackctlSpec>;
#[doc = "Audio frequency tracking loop control"]
pub mod aftrackctl;
#[doc = "BANDGAPCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bandgapctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`bandgapctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bandgapctl`]
module"]
#[doc(alias = "BANDGAPCTL")]
pub type Bandgapctl = crate::Reg<bandgapctl::BandgapctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod bandgapctl;
#[doc = "AFCLKSEL (rw) register accessor: Audio clock selection\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`afclksel::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`afclksel::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@afclksel`]
module"]
#[doc(alias = "AFCLKSEL")]
pub type Afclksel = crate::Reg<afclksel::AfclkselSpec>;
#[doc = "Audio clock selection"]
pub mod afclksel;
#[doc = "CANCLKSEL (rw) register accessor: CAN clock selection\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`canclksel::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`canclksel::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@canclksel`]
module"]
#[doc(alias = "CANCLKSEL")]
pub type Canclksel = crate::Reg<canclksel::CanclkselSpec>;
#[doc = "CAN clock selection"]
pub mod canclksel;
#[doc = "TRACKSTATAF (r) register accessor: AF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstataf::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trackstataf`]
module"]
#[doc(alias = "TRACKSTATAF")]
pub type Trackstataf = crate::Reg<trackstataf::TrackstatafSpec>;
#[doc = "AF tracking loop status information"]
pub mod trackstataf;
#[doc = "TRACKSTATAF1 (r) register accessor: AF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstataf1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trackstataf1`]
module"]
#[doc(alias = "TRACKSTATAF1")]
pub type Trackstataf1 = crate::Reg<trackstataf1::Trackstataf1Spec>;
#[doc = "AF tracking loop status information"]
pub mod trackstataf1;
#[doc = "TRACKSTATAF2 (rw) register accessor: AF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstataf2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trackstataf2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trackstataf2`]
module"]
#[doc(alias = "TRACKSTATAF2")]
pub type Trackstataf2 = crate::Reg<trackstataf2::Trackstataf2Spec>;
#[doc = "AF tracking loop status information"]
pub mod trackstataf2;
#[doc = "LOOPCFGAF (rw) register accessor: Configuration Register for the Audio frequency Tracking Loop\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`loopcfgaf::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`loopcfgaf::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@loopcfgaf`]
module"]
#[doc(alias = "LOOPCFGAF")]
pub type Loopcfgaf = crate::Reg<loopcfgaf::LoopcfgafSpec>;
#[doc = "Configuration Register for the Audio frequency Tracking Loop"]
pub mod loopcfgaf;
#[doc = "CTL (rw) register accessor: Control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`]
module"]
#[doc(alias = "CTL")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "Control"]
pub mod ctl;
#[doc = "STAT (r) register accessor: Status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`]
module"]
#[doc(alias = "STAT")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "Status"]
pub mod stat;
#[doc = "RESULT (r) register accessor: Result Result of last TDC conversion.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`result::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@result`]
module"]
#[doc(alias = "RESULT")]
pub type Result = crate::Reg<result::ResultSpec>;
#[doc = "Result Result of last TDC conversion."]
pub mod result;
#[doc = "SATCFG (rw) register accessor: Saturation Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`satcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`satcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@satcfg`]
module"]
#[doc(alias = "SATCFG")]
pub type Satcfg = crate::Reg<satcfg::SatcfgSpec>;
#[doc = "Saturation Configuration"]
pub mod satcfg;
#[doc = "TRIGSRC (rw) register accessor: Trigger Source Select source and polarity for TDC start and stop events. See the Technical Reference Manual for event timing requirements.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trigsrc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trigsrc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trigsrc`]
module"]
#[doc(alias = "TRIGSRC")]
pub type Trigsrc = crate::Reg<trigsrc::TrigsrcSpec>;
#[doc = "Trigger Source Select source and polarity for TDC start and stop events. See the Technical Reference Manual for event timing requirements."]
pub mod trigsrc;
#[doc = "TRIGCNT (rw) register accessor: Trigger Counter Stop-counter control and status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trigcnt::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trigcnt::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trigcnt`]
module"]
#[doc(alias = "TRIGCNT")]
pub type Trigcnt = crate::Reg<trigcnt::TrigcntSpec>;
#[doc = "Trigger Counter Stop-counter control and status."]
pub mod trigcnt;
#[doc = "TRIGCNTLOAD (rw) register accessor: Trigger Counter Load Stop-counter load.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trigcntload::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trigcntload::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trigcntload`]
module"]
#[doc(alias = "TRIGCNTLOAD")]
pub type Trigcntload = crate::Reg<trigcntload::TrigcntloadSpec>;
#[doc = "Trigger Counter Load Stop-counter load."]
pub mod trigcntload;
#[doc = "TRIGCNTCFG (rw) register accessor: Trigger Counter Configuration Stop-counter configuration.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trigcntcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trigcntcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trigcntcfg`]
module"]
#[doc(alias = "TRIGCNTCFG")]
pub type Trigcntcfg = crate::Reg<trigcntcfg::TrigcntcfgSpec>;
#[doc = "Trigger Counter Configuration Stop-counter configuration."]
pub mod trigcntcfg;
#[doc = "PRECTL (rw) register accessor: Prescaler Control The prescaler can be used to count events that are faster than the bus rate. It can be used to: - count pulses on a specified event from the asynchronous event bus. - prescale a specified event from the asynchronous event bus. To use the prescaler output as an event source in TDC measurements you must set both TRIGSRC.START_SRC and TRIGSRC.STOP_SRC to TDC_PRE. It is recommended to use the prescaler when the signal frequency to measure exceeds 1/10th of the bus rate.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`prectl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`prectl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@prectl`]
module"]
#[doc(alias = "PRECTL")]
pub type Prectl = crate::Reg<prectl::PrectlSpec>;
#[doc = "Prescaler Control The prescaler can be used to count events that are faster than the bus rate. It can be used to: - count pulses on a specified event from the asynchronous event bus. - prescale a specified event from the asynchronous event bus. To use the prescaler output as an event source in TDC measurements you must set both TRIGSRC.START_SRC and TRIGSRC.STOP_SRC to TDC_PRE. It is recommended to use the prescaler when the signal frequency to measure exceeds 1/10th of the bus rate."]
pub mod prectl;
#[doc = "PRECNTR (rw) register accessor: Prescaler Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`precntr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`precntr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@precntr`]
module"]
#[doc(alias = "PRECNTR")]
pub type Precntr = crate::Reg<precntr::PrecntrSpec>;
#[doc = "Prescaler Counter"]
pub mod precntr;
#[doc = "CNT (rw) register accessor: WDT counter value register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cnt::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cnt::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cnt`]
module"]
#[doc(alias = "CNT")]
pub type Cnt = crate::Reg<cnt::CntSpec>;
#[doc = "WDT counter value register"]
pub mod cnt;
#[doc = "TEST (rw) register accessor: WDT test mode register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`test::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`test::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@test`]
module"]
#[doc(alias = "TEST")]
pub type Test = crate::Reg<test::TestSpec>;
#[doc = "WDT test mode register"]
pub mod test;
#[doc = "LOCK (rw) register accessor: WDT lock register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lock::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lock::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lock`]
module"]
#[doc(alias = "LOCK")]
pub type Lock = crate::Reg<lock::LockSpec>;
#[doc = "WDT lock register"]
pub mod lock;
