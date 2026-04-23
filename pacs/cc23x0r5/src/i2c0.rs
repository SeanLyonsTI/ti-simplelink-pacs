#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    toar: Toar,
    _reserved_1_tctl: [u8; 0x04],
    tdr: Tdr,
    timr: Timr,
    tris: Tris,
    tmis: Tmis,
    ticr: Ticr,
    _reserved7: [u8; 0x07e4],
    cta: Cta,
    _reserved_8_cctl: [u8; 0x04],
    cdr: Cdr,
    ctpr: Ctpr,
    cimr: Cimr,
    cris: Cris,
    cmis: Cmis,
    cicr: Cicr,
    ccr: Ccr,
}
impl RegisterBlock {
    #[doc = "0x00 - Target Own Address This register consists of seven address bits that identify this I2C device on the I2C bus."]
    #[inline(always)]
    pub const fn toar(&self) -> &Toar {
        &self.toar
    }
    #[doc = "0x04 - Target control This registers functions as a target control register"]
    #[inline(always)]
    pub const fn tctl(&self) -> &Tctl {
        unsafe { &*(self as *const Self).cast::<u8>().add(4).cast() }
    }
    #[doc = "0x04 - Target status This register functions as a status register of the target."]
    #[inline(always)]
    pub const fn tsta(&self) -> &Tsta {
        unsafe { &*(self as *const Self).cast::<u8>().add(4).cast() }
    }
    #[doc = "0x08 - Target data register This register contains the data to be transmitted when in the target transmit state, and the data received when in the target receive state."]
    #[inline(always)]
    pub const fn tdr(&self) -> &Tdr {
        &self.tdr
    }
    #[doc = "0x0c - Target interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt"]
    #[inline(always)]
    pub const fn timr(&self) -> &Timr {
        &self.timr
    }
    #[doc = "0x10 - Target raw interrupt status This register shows the unmasked interrupt status."]
    #[inline(always)]
    pub const fn tris(&self) -> &Tris {
        &self.tris
    }
    #[doc = "0x14 - Target Masked Interrupt Status This register shows which interrupt is active (based on result from TRIS and TIMR registers)."]
    #[inline(always)]
    pub const fn tmis(&self) -> &Tmis {
        &self.tmis
    }
    #[doc = "0x18 - Target Interrupt Clear This register clears the raw interrupt TRIS"]
    #[inline(always)]
    pub const fn ticr(&self) -> &Ticr {
        &self.ticr
    }
    #[doc = "0x800 - Controller target address This register contains seven address bits of the target to be accessed by the controller (a6-a0), and an CTA.RS bit determining if the next operation is a receive or transmit"]
    #[inline(always)]
    pub const fn cta(&self) -> &Cta {
        &self.cta
    }
    #[doc = "0x804 - Controller control This register functions as a controller control register"]
    #[inline(always)]
    pub const fn cctl(&self) -> &Cctl {
        unsafe { &*(self as *const Self).cast::<u8>().add(2052).cast() }
    }
    #[doc = "0x804 - Controller status This register functions as a controller status register"]
    #[inline(always)]
    pub const fn csta(&self) -> &Csta {
        unsafe { &*(self as *const Self).cast::<u8>().add(2052).cast() }
    }
    #[doc = "0x808 - Controller data This register contains the data to be transmitted when in the controller transmit state and the data received when in the controller receive state."]
    #[inline(always)]
    pub const fn cdr(&self) -> &Cdr {
        &self.cdr
    }
    #[doc = "0x80c - Controller timer period This register specifies the period of the SCL clock."]
    #[inline(always)]
    pub const fn ctpr(&self) -> &Ctpr {
        &self.ctpr
    }
    #[doc = "0x810 - Controller interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt."]
    #[inline(always)]
    pub const fn cimr(&self) -> &Cimr {
        &self.cimr
    }
    #[doc = "0x814 - Controller raw interrupt status This register shows the unmasked interrupt status."]
    #[inline(always)]
    pub const fn cris(&self) -> &Cris {
        &self.cris
    }
    #[doc = "0x818 - Controller masked interrupt status This register shows which interrupt is active (based on result from CRIS and CIMR registers)."]
    #[inline(always)]
    pub const fn cmis(&self) -> &Cmis {
        &self.cmis
    }
    #[doc = "0x81c - Controller interrupt clear This register clears the raw and masked interrupt."]
    #[inline(always)]
    pub const fn cicr(&self) -> &Cicr {
        &self.cicr
    }
    #[doc = "0x820 - Controller Configuration This register configures the mode (Controller or Target) and sets the interface for test mode loopback."]
    #[inline(always)]
    pub const fn ccr(&self) -> &Ccr {
        &self.ccr
    }
}
#[doc = "TOAR (rw) register accessor: Target Own Address This register consists of seven address bits that identify this I2C device on the I2C bus.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`toar::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`toar::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@toar`]
module"]
#[doc(alias = "TOAR")]
pub type Toar = crate::Reg<toar::ToarSpec>;
#[doc = "Target Own Address This register consists of seven address bits that identify this I2C device on the I2C bus."]
pub mod toar;
#[doc = "TSTA (r) register accessor: Target status This register functions as a status register of the target.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsta`]
module"]
#[doc(alias = "TSTA")]
pub type Tsta = crate::Reg<tsta::TstaSpec>;
#[doc = "Target status This register functions as a status register of the target."]
pub mod tsta;
#[doc = "TCTL (rw) register accessor: Target control This registers functions as a target control register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tctl`]
module"]
#[doc(alias = "TCTL")]
pub type Tctl = crate::Reg<tctl::TctlSpec>;
#[doc = "Target control This registers functions as a target control register"]
pub mod tctl;
#[doc = "TDR (rw) register accessor: Target data register This register contains the data to be transmitted when in the target transmit state, and the data received when in the target receive state.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdr`]
module"]
#[doc(alias = "TDR")]
pub type Tdr = crate::Reg<tdr::TdrSpec>;
#[doc = "Target data register This register contains the data to be transmitted when in the target transmit state, and the data received when in the target receive state."]
pub mod tdr;
#[doc = "TIMR (rw) register accessor: Target interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timr`]
module"]
#[doc(alias = "TIMR")]
pub type Timr = crate::Reg<timr::TimrSpec>;
#[doc = "Target interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt"]
pub mod timr;
#[doc = "TRIS (r) register accessor: Target raw interrupt status This register shows the unmasked interrupt status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tris::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tris`]
module"]
#[doc(alias = "TRIS")]
pub type Tris = crate::Reg<tris::TrisSpec>;
#[doc = "Target raw interrupt status This register shows the unmasked interrupt status."]
pub mod tris;
#[doc = "TMIS (r) register accessor: Target Masked Interrupt Status This register shows which interrupt is active (based on result from TRIS and TIMR registers).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmis::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmis`]
module"]
#[doc(alias = "TMIS")]
pub type Tmis = crate::Reg<tmis::TmisSpec>;
#[doc = "Target Masked Interrupt Status This register shows which interrupt is active (based on result from TRIS and TIMR registers)."]
pub mod tmis;
#[doc = "TICR (rw) register accessor: Target Interrupt Clear This register clears the raw interrupt TRIS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ticr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ticr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ticr`]
module"]
#[doc(alias = "TICR")]
pub type Ticr = crate::Reg<ticr::TicrSpec>;
#[doc = "Target Interrupt Clear This register clears the raw interrupt TRIS"]
pub mod ticr;
#[doc = "CTA (rw) register accessor: Controller target address This register contains seven address bits of the target to be accessed by the controller (a6-a0), and an CTA.RS bit determining if the next operation is a receive or transmit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cta`]
module"]
#[doc(alias = "CTA")]
pub type Cta = crate::Reg<cta::CtaSpec>;
#[doc = "Controller target address This register contains seven address bits of the target to be accessed by the controller (a6-a0), and an CTA.RS bit determining if the next operation is a receive or transmit"]
pub mod cta;
#[doc = "CSTA (r) register accessor: Controller status This register functions as a controller status register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`csta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@csta`]
module"]
#[doc(alias = "CSTA")]
pub type Csta = crate::Reg<csta::CstaSpec>;
#[doc = "Controller status This register functions as a controller status register"]
pub mod csta;
#[doc = "CCTL (rw) register accessor: Controller control This register functions as a controller control register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cctl`]
module"]
#[doc(alias = "CCTL")]
pub type Cctl = crate::Reg<cctl::CctlSpec>;
#[doc = "Controller control This register functions as a controller control register"]
pub mod cctl;
#[doc = "CDR (rw) register accessor: Controller data This register contains the data to be transmitted when in the controller transmit state and the data received when in the controller receive state.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cdr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cdr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cdr`]
module"]
#[doc(alias = "CDR")]
pub type Cdr = crate::Reg<cdr::CdrSpec>;
#[doc = "Controller data This register contains the data to be transmitted when in the controller transmit state and the data received when in the controller receive state."]
pub mod cdr;
#[doc = "CTPR (rw) register accessor: Controller timer period This register specifies the period of the SCL clock.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctpr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctpr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctpr`]
module"]
#[doc(alias = "CTPR")]
pub type Ctpr = crate::Reg<ctpr::CtprSpec>;
#[doc = "Controller timer period This register specifies the period of the SCL clock."]
pub mod ctpr;
#[doc = "CIMR (rw) register accessor: Controller interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cimr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cimr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cimr`]
module"]
#[doc(alias = "CIMR")]
pub type Cimr = crate::Reg<cimr::CimrSpec>;
#[doc = "Controller interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt."]
pub mod cimr;
#[doc = "CRIS (r) register accessor: Controller raw interrupt status This register shows the unmasked interrupt status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cris::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cris`]
module"]
#[doc(alias = "CRIS")]
pub type Cris = crate::Reg<cris::CrisSpec>;
#[doc = "Controller raw interrupt status This register shows the unmasked interrupt status."]
pub mod cris;
#[doc = "CMIS (r) register accessor: Controller masked interrupt status This register shows which interrupt is active (based on result from CRIS and CIMR registers).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmis::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmis`]
module"]
#[doc(alias = "CMIS")]
pub type Cmis = crate::Reg<cmis::CmisSpec>;
#[doc = "Controller masked interrupt status This register shows which interrupt is active (based on result from CRIS and CIMR registers)."]
pub mod cmis;
#[doc = "CICR (rw) register accessor: Controller interrupt clear This register clears the raw and masked interrupt.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cicr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cicr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cicr`]
module"]
#[doc(alias = "CICR")]
pub type Cicr = crate::Reg<cicr::CicrSpec>;
#[doc = "Controller interrupt clear This register clears the raw and masked interrupt."]
pub mod cicr;
#[doc = "CCR (rw) register accessor: Controller Configuration This register configures the mode (Controller or Target) and sets the interface for test mode loopback.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ccr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ccr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccr`]
module"]
#[doc(alias = "CCR")]
pub type Ccr = crate::Reg<ccr::CcrSpec>;
#[doc = "Controller Configuration This register configures the mode (Controller or Target) and sets the interface for test mode loopback."]
pub mod ccr;
