#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    wclksrc: Wclksrc,
    dmacfg: Dmacfg,
    dircfg: Dircfg,
    fmtcfg: Fmtcfg,
    wmask0: Wmask0,
    wmask1: Wmask1,
    _reserved6: [u8; 0x08],
    inptrnxt: Inptrnxt,
    inptr: Inptr,
    outptrnxt: Outptrnxt,
    outptr: Outptr,
    _reserved10: [u8; 0x04],
    stmpctl: Stmpctl,
    stmpxcntcapt0: Stmpxcntcapt0,
    stmpxper: Stmpxper,
    stmpwcntcapt0: Stmpwcntcapt0,
    stmpwper: Stmpwper,
    stmpintrig: Stmpintrig,
    stmpouttrig: Stmpouttrig,
    stmpwset: Stmpwset,
    stmpwadd: Stmpwadd,
    stmpxpermin: Stmpxpermin,
    stmpwcnt: Stmpwcnt,
    stmpxcnt: Stmpxcnt,
    _reserved22: [u8; 0x0c],
    irqmask: Irqmask,
    irqflags: Irqflags,
    irqset: Irqset,
    irqclr: Irqclr,
    mclkdiv: Mclkdiv,
    bclkdiv: Bclkdiv,
    wclkdiv: Wclkdiv,
    clkctl: Clkctl,
    dtb: Dtb,
}
impl RegisterBlock {
    #[doc = "0x00 - This register configures the WCLK Source"]
    #[inline(always)]
    pub const fn wclksrc(&self) -> &Wclksrc {
        &self.wclksrc
    }
    #[doc = "0x04 - This register configures DMA buffer size"]
    #[inline(always)]
    pub const fn dmacfg(&self) -> &Dmacfg {
        &self.dmacfg
    }
    #[doc = "0x08 - This register configures the direction of data pins(AD0/AD1)"]
    #[inline(always)]
    pub const fn dircfg(&self) -> &Dircfg {
        &self.dircfg
    }
    #[doc = "0x0c - This register configures the serial interface format"]
    #[inline(always)]
    pub const fn fmtcfg(&self) -> &Fmtcfg {
        &self.fmtcfg
    }
    #[doc = "0x10 - This register configures the word selection dit mask for data pin 0(AD0)"]
    #[inline(always)]
    pub const fn wmask0(&self) -> &Wmask0 {
        &self.wmask0
    }
    #[doc = "0x14 - This register configures the word selection dit mask for data pin 1(AD1)"]
    #[inline(always)]
    pub const fn wmask1(&self) -> &Wmask1 {
        &self.wmask1
    }
    #[doc = "0x20 - This register configures DMA input buffer next pointer"]
    #[inline(always)]
    pub const fn inptrnxt(&self) -> &Inptrnxt {
        &self.inptrnxt
    }
    #[doc = "0x24 - This register configures the DMA input buffer current pointer"]
    #[inline(always)]
    pub const fn inptr(&self) -> &Inptr {
        &self.inptr
    }
    #[doc = "0x28 - This register configures DMA output buffer next pointer"]
    #[inline(always)]
    pub const fn outptrnxt(&self) -> &Outptrnxt {
        &self.outptrnxt
    }
    #[doc = "0x2c - This register configures DMA output buffer current pointer"]
    #[inline(always)]
    pub const fn outptr(&self) -> &Outptr {
        &self.outptr
    }
    #[doc = "0x34 - This register controls the samplestamp generator."]
    #[inline(always)]
    pub const fn stmpctl(&self) -> &Stmpctl {
        &self.stmpctl
    }
    #[doc = "0x38 - This register gives the captured XOSC counter value, capture channel 0"]
    #[inline(always)]
    pub const fn stmpxcntcapt0(&self) -> &Stmpxcntcapt0 {
        &self.stmpxcntcapt0
    }
    #[doc = "0x3c - The register gives the XOSC period value"]
    #[inline(always)]
    pub const fn stmpxper(&self) -> &Stmpxper {
        &self.stmpxper
    }
    #[doc = "0x40 - This register gives the captured WCLK counter value, capture channel 0"]
    #[inline(always)]
    pub const fn stmpwcntcapt0(&self) -> &Stmpwcntcapt0 {
        &self.stmpwcntcapt0
    }
    #[doc = "0x44 - This register configures WCLK counter period value"]
    #[inline(always)]
    pub const fn stmpwper(&self) -> &Stmpwper {
        &self.stmpwper
    }
    #[doc = "0x48 - This register configures WCLK counter trigger value for input pins"]
    #[inline(always)]
    pub const fn stmpintrig(&self) -> &Stmpintrig {
        &self.stmpintrig
    }
    #[doc = "0x4c - This register configures WCLK counter trigger value for output pins"]
    #[inline(always)]
    pub const fn stmpouttrig(&self) -> &Stmpouttrig {
        &self.stmpouttrig
    }
    #[doc = "0x50 - This register confiures WCLK counter set operation"]
    #[inline(always)]
    pub const fn stmpwset(&self) -> &Stmpwset {
        &self.stmpwset
    }
    #[doc = "0x54 - This register configures WCLK counter add operation"]
    #[inline(always)]
    pub const fn stmpwadd(&self) -> &Stmpwadd {
        &self.stmpwadd
    }
    #[doc = "0x58 - This register configures XOSC minimum period value Minimum Value of STMPXPER"]
    #[inline(always)]
    pub const fn stmpxpermin(&self) -> &Stmpxpermin {
        &self.stmpxpermin
    }
    #[doc = "0x5c - This register gives the current value of WLCK counter"]
    #[inline(always)]
    pub const fn stmpwcnt(&self) -> &Stmpwcnt {
        &self.stmpwcnt
    }
    #[doc = "0x60 - This register gives the current value XOSC counter"]
    #[inline(always)]
    pub const fn stmpxcnt(&self) -> &Stmpxcnt {
        &self.stmpxcnt
    }
    #[doc = "0x70 - Interrupt Mask Register Selects mask states of the flags in IRQFLAGS that contribute to the I2S_IRQ event."]
    #[inline(always)]
    pub const fn irqmask(&self) -> &Irqmask {
        &self.irqmask
    }
    #[doc = "0x74 - This registers gives the raw interrupt status"]
    #[inline(always)]
    pub const fn irqflags(&self) -> &Irqflags {
        &self.irqflags
    }
    #[doc = "0x78 - Interrupt Set Register. This register can be used by software for diagnostics and safety checking purposes."]
    #[inline(always)]
    pub const fn irqset(&self) -> &Irqset {
        &self.irqset
    }
    #[doc = "0x7c - Interrupt clear register. This register allows software to clear interrupts."]
    #[inline(always)]
    pub const fn irqclr(&self) -> &Irqclr {
        &self.irqclr
    }
    #[doc = "0x80 - This field configures MCLK division ratio"]
    #[inline(always)]
    pub const fn mclkdiv(&self) -> &Mclkdiv {
        &self.mclkdiv
    }
    #[doc = "0x84 - This field configures BCLK division ratio"]
    #[inline(always)]
    pub const fn bclkdiv(&self) -> &Bclkdiv {
        &self.bclkdiv
    }
    #[doc = "0x88 - This field configures WCLK division ratio"]
    #[inline(always)]
    pub const fn wclkdiv(&self) -> &Wclkdiv {
        &self.wclkdiv
    }
    #[doc = "0x8c - This register controls internal audio clock"]
    #[inline(always)]
    pub const fn clkctl(&self) -> &Clkctl {
        &self.clkctl
    }
    #[doc = "0x90 - Digital test bus control"]
    #[inline(always)]
    pub const fn dtb(&self) -> &Dtb {
        &self.dtb
    }
}
#[doc = "WCLKSRC (rw) register accessor: This register configures the WCLK Source\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wclksrc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wclksrc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wclksrc`]
module"]
#[doc(alias = "WCLKSRC")]
pub type Wclksrc = crate::Reg<wclksrc::WclksrcSpec>;
#[doc = "This register configures the WCLK Source"]
pub mod wclksrc;
#[doc = "DMACFG (rw) register accessor: This register configures DMA buffer size\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dmacfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dmacfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmacfg`]
module"]
#[doc(alias = "DMACFG")]
pub type Dmacfg = crate::Reg<dmacfg::DmacfgSpec>;
#[doc = "This register configures DMA buffer size"]
pub mod dmacfg;
#[doc = "DIRCFG (rw) register accessor: This register configures the direction of data pins(AD0/AD1)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dircfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dircfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dircfg`]
module"]
#[doc(alias = "DIRCFG")]
pub type Dircfg = crate::Reg<dircfg::DircfgSpec>;
#[doc = "This register configures the direction of data pins(AD0/AD1)"]
pub mod dircfg;
#[doc = "FMTCFG (rw) register accessor: This register configures the serial interface format\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fmtcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fmtcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmtcfg`]
module"]
#[doc(alias = "FMTCFG")]
pub type Fmtcfg = crate::Reg<fmtcfg::FmtcfgSpec>;
#[doc = "This register configures the serial interface format"]
pub mod fmtcfg;
#[doc = "WMASK0 (rw) register accessor: This register configures the word selection dit mask for data pin 0(AD0)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wmask0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wmask0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wmask0`]
module"]
#[doc(alias = "WMASK0")]
pub type Wmask0 = crate::Reg<wmask0::Wmask0Spec>;
#[doc = "This register configures the word selection dit mask for data pin 0(AD0)"]
pub mod wmask0;
#[doc = "WMASK1 (rw) register accessor: This register configures the word selection dit mask for data pin 1(AD1)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wmask1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wmask1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wmask1`]
module"]
#[doc(alias = "WMASK1")]
pub type Wmask1 = crate::Reg<wmask1::Wmask1Spec>;
#[doc = "This register configures the word selection dit mask for data pin 1(AD1)"]
pub mod wmask1;
#[doc = "INPTRNXT (rw) register accessor: This register configures DMA input buffer next pointer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`inptrnxt::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`inptrnxt::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inptrnxt`]
module"]
#[doc(alias = "INPTRNXT")]
pub type Inptrnxt = crate::Reg<inptrnxt::InptrnxtSpec>;
#[doc = "This register configures DMA input buffer next pointer"]
pub mod inptrnxt;
#[doc = "INPTR (rw) register accessor: This register configures the DMA input buffer current pointer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`inptr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`inptr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inptr`]
module"]
#[doc(alias = "INPTR")]
pub type Inptr = crate::Reg<inptr::InptrSpec>;
#[doc = "This register configures the DMA input buffer current pointer"]
pub mod inptr;
#[doc = "OUTPTRNXT (rw) register accessor: This register configures DMA output buffer next pointer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`outptrnxt::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`outptrnxt::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@outptrnxt`]
module"]
#[doc(alias = "OUTPTRNXT")]
pub type Outptrnxt = crate::Reg<outptrnxt::OutptrnxtSpec>;
#[doc = "This register configures DMA output buffer next pointer"]
pub mod outptrnxt;
#[doc = "OUTPTR (rw) register accessor: This register configures DMA output buffer current pointer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`outptr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`outptr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@outptr`]
module"]
#[doc(alias = "OUTPTR")]
pub type Outptr = crate::Reg<outptr::OutptrSpec>;
#[doc = "This register configures DMA output buffer current pointer"]
pub mod outptr;
#[doc = "STMPCTL (rw) register accessor: This register controls the samplestamp generator.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpctl`]
module"]
#[doc(alias = "STMPCTL")]
pub type Stmpctl = crate::Reg<stmpctl::StmpctlSpec>;
#[doc = "This register controls the samplestamp generator."]
pub mod stmpctl;
#[doc = "STMPXCNTCAPT0 (r) register accessor: This register gives the captured XOSC counter value, capture channel 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxcntcapt0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpxcntcapt0`]
module"]
#[doc(alias = "STMPXCNTCAPT0")]
pub type Stmpxcntcapt0 = crate::Reg<stmpxcntcapt0::Stmpxcntcapt0Spec>;
#[doc = "This register gives the captured XOSC counter value, capture channel 0"]
pub mod stmpxcntcapt0;
#[doc = "STMPXPER (r) register accessor: The register gives the XOSC period value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxper::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpxper`]
module"]
#[doc(alias = "STMPXPER")]
pub type Stmpxper = crate::Reg<stmpxper::StmpxperSpec>;
#[doc = "The register gives the XOSC period value"]
pub mod stmpxper;
#[doc = "STMPWCNTCAPT0 (r) register accessor: This register gives the captured WCLK counter value, capture channel 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwcntcapt0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpwcntcapt0`]
module"]
#[doc(alias = "STMPWCNTCAPT0")]
pub type Stmpwcntcapt0 = crate::Reg<stmpwcntcapt0::Stmpwcntcapt0Spec>;
#[doc = "This register gives the captured WCLK counter value, capture channel 0"]
pub mod stmpwcntcapt0;
#[doc = "STMPWPER (rw) register accessor: This register configures WCLK counter period value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwper::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpwper::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpwper`]
module"]
#[doc(alias = "STMPWPER")]
pub type Stmpwper = crate::Reg<stmpwper::StmpwperSpec>;
#[doc = "This register configures WCLK counter period value"]
pub mod stmpwper;
#[doc = "STMPINTRIG (rw) register accessor: This register configures WCLK counter trigger value for input pins\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpintrig::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpintrig::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpintrig`]
module"]
#[doc(alias = "STMPINTRIG")]
pub type Stmpintrig = crate::Reg<stmpintrig::StmpintrigSpec>;
#[doc = "This register configures WCLK counter trigger value for input pins"]
pub mod stmpintrig;
#[doc = "STMPOUTTRIG (rw) register accessor: This register configures WCLK counter trigger value for output pins\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpouttrig::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpouttrig::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpouttrig`]
module"]
#[doc(alias = "STMPOUTTRIG")]
pub type Stmpouttrig = crate::Reg<stmpouttrig::StmpouttrigSpec>;
#[doc = "This register configures WCLK counter trigger value for output pins"]
pub mod stmpouttrig;
#[doc = "STMPWSET (rw) register accessor: This register confiures WCLK counter set operation\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwset::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpwset::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpwset`]
module"]
#[doc(alias = "STMPWSET")]
pub type Stmpwset = crate::Reg<stmpwset::StmpwsetSpec>;
#[doc = "This register confiures WCLK counter set operation"]
pub mod stmpwset;
#[doc = "STMPWADD (rw) register accessor: This register configures WCLK counter add operation\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwadd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpwadd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpwadd`]
module"]
#[doc(alias = "STMPWADD")]
pub type Stmpwadd = crate::Reg<stmpwadd::StmpwaddSpec>;
#[doc = "This register configures WCLK counter add operation"]
pub mod stmpwadd;
#[doc = "STMPXPERMIN (rw) register accessor: This register configures XOSC minimum period value Minimum Value of STMPXPER\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxpermin::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpxpermin::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpxpermin`]
module"]
#[doc(alias = "STMPXPERMIN")]
pub type Stmpxpermin = crate::Reg<stmpxpermin::StmpxperminSpec>;
#[doc = "This register configures XOSC minimum period value Minimum Value of STMPXPER"]
pub mod stmpxpermin;
#[doc = "STMPWCNT (r) register accessor: This register gives the current value of WLCK counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwcnt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpwcnt`]
module"]
#[doc(alias = "STMPWCNT")]
pub type Stmpwcnt = crate::Reg<stmpwcnt::StmpwcntSpec>;
#[doc = "This register gives the current value of WLCK counter"]
pub mod stmpwcnt;
#[doc = "STMPXCNT (r) register accessor: This register gives the current value XOSC counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxcnt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stmpxcnt`]
module"]
#[doc(alias = "STMPXCNT")]
pub type Stmpxcnt = crate::Reg<stmpxcnt::StmpxcntSpec>;
#[doc = "This register gives the current value XOSC counter"]
pub mod stmpxcnt;
#[doc = "IRQMASK (rw) register accessor: Interrupt Mask Register Selects mask states of the flags in IRQFLAGS that contribute to the I2S_IRQ event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`irqmask::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irqmask::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irqmask`]
module"]
#[doc(alias = "IRQMASK")]
pub type Irqmask = crate::Reg<irqmask::IrqmaskSpec>;
#[doc = "Interrupt Mask Register Selects mask states of the flags in IRQFLAGS that contribute to the I2S_IRQ event."]
pub mod irqmask;
#[doc = "IRQFLAGS (r) register accessor: This registers gives the raw interrupt status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`irqflags::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irqflags`]
module"]
#[doc(alias = "IRQFLAGS")]
pub type Irqflags = crate::Reg<irqflags::IrqflagsSpec>;
#[doc = "This registers gives the raw interrupt status"]
pub mod irqflags;
#[doc = "IRQSET (w) register accessor: Interrupt Set Register. This register can be used by software for diagnostics and safety checking purposes.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irqset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irqset`]
module"]
#[doc(alias = "IRQSET")]
pub type Irqset = crate::Reg<irqset::IrqsetSpec>;
#[doc = "Interrupt Set Register. This register can be used by software for diagnostics and safety checking purposes."]
pub mod irqset;
#[doc = "IRQCLR (w) register accessor: Interrupt clear register. This register allows software to clear interrupts.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irqclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irqclr`]
module"]
#[doc(alias = "IRQCLR")]
pub type Irqclr = crate::Reg<irqclr::IrqclrSpec>;
#[doc = "Interrupt clear register. This register allows software to clear interrupts."]
pub mod irqclr;
#[doc = "MCLKDIV (rw) register accessor: This field configures MCLK division ratio\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mclkdiv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mclkdiv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mclkdiv`]
module"]
#[doc(alias = "MCLKDIV")]
pub type Mclkdiv = crate::Reg<mclkdiv::MclkdivSpec>;
#[doc = "This field configures MCLK division ratio"]
pub mod mclkdiv;
#[doc = "BCLKDIV (rw) register accessor: This field configures BCLK division ratio\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bclkdiv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`bclkdiv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bclkdiv`]
module"]
#[doc(alias = "BCLKDIV")]
pub type Bclkdiv = crate::Reg<bclkdiv::BclkdivSpec>;
#[doc = "This field configures BCLK division ratio"]
pub mod bclkdiv;
#[doc = "WCLKDIV (rw) register accessor: This field configures WCLK division ratio\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wclkdiv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wclkdiv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wclkdiv`]
module"]
#[doc(alias = "WCLKDIV")]
pub type Wclkdiv = crate::Reg<wclkdiv::WclkdivSpec>;
#[doc = "This field configures WCLK division ratio"]
pub mod wclkdiv;
#[doc = "CLKCTL (rw) register accessor: This register controls internal audio clock\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`clkctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clkctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clkctl`]
module"]
#[doc(alias = "CLKCTL")]
pub type Clkctl = crate::Reg<clkctl::ClkctlSpec>;
#[doc = "This register controls internal audio clock"]
pub mod clkctl;
#[doc = "DTB (rw) register accessor: Digital test bus control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtb`]
module"]
#[doc(alias = "DTB")]
pub type Dtb = crate::Reg<dtb::DtbSpec>;
#[doc = "Digital test bus control"]
pub mod dtb;
