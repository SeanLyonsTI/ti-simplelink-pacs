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
    _reserved8: [u8; 0x07a0],
    enable: Enable,
    fwsrc: Fwsrc,
    init: Init,
    pdreq: Pdreq,
    api: Api,
    msgbox: Msgbox,
    cmdpar0: Cmdpar0,
    cmdpar1: Cmdpar1,
    cmdpar2: Cmdpar2,
    cmdpar3: Cmdpar3,
    cmdpar4: Cmdpar4,
    cmdpar5: Cmdpar5,
    strobes: Strobes,
    irq: Irq,
    evt: Evt,
    evtmsk: Evtmsk,
    evtclr: Evtclr,
    gpo: Gpo,
    gpoe: Gpoe,
    gpi: Gpi,
    trcctl: Trcctl,
    trcstat: Trcstat,
    trccmd: Trccmd,
    trcpar0: Trcpar0,
    trcpar1: Trcpar1,
    timctl: Timctl,
    timinc: Timinc,
    timper: Timper,
    timcnt: Timcnt,
    timcapt: Timcapt,
    lsectl: Lsectl,
    lsestart: Lsestart,
    lsebasesrca: Lsebasesrca,
    lsemodesrca: Lsemodesrca,
    lsesubmodesrca: Lsesubmodesrca,
    lsensrca: Lsensrca,
    lsemsrca: Lsemsrca,
    lseelementsrca: Lseelementsrca,
    lsestridesrca: Lsestridesrca,
    lsebasedsta: Lsebasedsta,
    lsemodedsta: Lsemodedsta,
    lsesubmodedsta: Lsesubmodedsta,
    lsendsta: Lsendsta,
    lsemdsta: Lsemdsta,
    lseelementdsta: Lseelementdsta,
    lsestridedsta: Lsestridedsta,
    lsebasesrcb: Lsebasesrcb,
    lsemodesrcb: Lsemodesrcb,
    lsesubmodesrcb: Lsesubmodesrcb,
    lsensrcb: Lsensrcb,
    lsemsrcb: Lsemsrcb,
    lseelementsrcb: Lseelementsrcb,
    lsestridesrcb: Lsestridesrcb,
    lsebasedstb: Lsebasedstb,
    lsemodedstb: Lsemodedstb,
    lsesubmodedstb: Lsesubmodedstb,
    lsendstb: Lsendstb,
    lsemdstb: Lsemdstb,
    lseelementdstb: Lseelementdstb,
    lsestridedstb: Lsestridedstb,
    xbar0: Xbar0,
    xbar1: Xbar1,
    xbar2: Xbar2,
    r2c: R2c,
    fmul0: Fmul0,
    fmul1: Fmul1,
    ucrd: Ucrd,
    addsub: Addsub,
    addsubdecacc: Addsubdecacc,
    addsubstat: Addsubstat,
    maxmin: Maxmin,
    maxmindecacc: Maxmindecacc,
    maxminindex: Maxminindex,
    fx2fp: Fx2fp,
    fx2fpr: Fx2fpr,
    fx2fpconvr: Fx2fpconvr,
    fdiv: Fdiv,
    fdivstat: Fdivstat,
    _reserved86: [u8; 0x02c8],
    cfg: Cfg,
    ch1cmd: Ch1cmd,
    ch2cmd: Ch2cmd,
    ch3cmd: Ch3cmd,
    _reserved90: [u8; 0x04],
    ch1par01: Ch1par01,
    ch2par01: Ch2par01,
    ch3par01: Ch3par01,
    _reserved93: [u8; 0x04],
    ch1par23: Ch1par23,
    ch2par23: Ch2par23,
    ch3par23: Ch3par23,
}
impl RegisterBlock {
    #[doc = "0x00 - IP Description"]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x44 - Interrupt mask register"]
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
    #[doc = "0x5c - Interrupt mask clear register"]
    #[inline(always)]
    pub const fn imclr(&self) -> &Imclr {
        &self.imclr
    }
    #[doc = "0x800 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn enable(&self) -> &Enable {
        &self.enable
    }
    #[doc = "0x804 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fwsrc(&self) -> &Fwsrc {
        &self.fwsrc
    }
    #[doc = "0x808 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn init(&self) -> &Init {
        &self.init
    }
    #[doc = "0x80c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pdreq(&self) -> &Pdreq {
        &self.pdreq
    }
    #[doc = "0x810 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn api(&self) -> &Api {
        &self.api
    }
    #[doc = "0x814 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn msgbox(&self) -> &Msgbox {
        &self.msgbox
    }
    #[doc = "0x818 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar0(&self) -> &Cmdpar0 {
        &self.cmdpar0
    }
    #[doc = "0x81c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar1(&self) -> &Cmdpar1 {
        &self.cmdpar1
    }
    #[doc = "0x820 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar2(&self) -> &Cmdpar2 {
        &self.cmdpar2
    }
    #[doc = "0x824 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar3(&self) -> &Cmdpar3 {
        &self.cmdpar3
    }
    #[doc = "0x828 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar4(&self) -> &Cmdpar4 {
        &self.cmdpar4
    }
    #[doc = "0x82c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar5(&self) -> &Cmdpar5 {
        &self.cmdpar5
    }
    #[doc = "0x830 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strobes(&self) -> &Strobes {
        &self.strobes
    }
    #[doc = "0x834 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn irq(&self) -> &Irq {
        &self.irq
    }
    #[doc = "0x838 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt(&self) -> &Evt {
        &self.evt
    }
    #[doc = "0x83c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk(&self) -> &Evtmsk {
        &self.evtmsk
    }
    #[doc = "0x840 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr(&self) -> &Evtclr {
        &self.evtclr
    }
    #[doc = "0x844 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpo(&self) -> &Gpo {
        &self.gpo
    }
    #[doc = "0x848 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoe(&self) -> &Gpoe {
        &self.gpoe
    }
    #[doc = "0x84c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpi(&self) -> &Gpi {
        &self.gpi
    }
    #[doc = "0x850 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcctl(&self) -> &Trcctl {
        &self.trcctl
    }
    #[doc = "0x854 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcstat(&self) -> &Trcstat {
        &self.trcstat
    }
    #[doc = "0x858 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trccmd(&self) -> &Trccmd {
        &self.trccmd
    }
    #[doc = "0x85c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar0(&self) -> &Trcpar0 {
        &self.trcpar0
    }
    #[doc = "0x860 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar1(&self) -> &Trcpar1 {
        &self.trcpar1
    }
    #[doc = "0x864 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl(&self) -> &Timctl {
        &self.timctl
    }
    #[doc = "0x868 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timinc(&self) -> &Timinc {
        &self.timinc
    }
    #[doc = "0x86c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper(&self) -> &Timper {
        &self.timper
    }
    #[doc = "0x870 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcnt(&self) -> &Timcnt {
        &self.timcnt
    }
    #[doc = "0x874 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt(&self) -> &Timcapt {
        &self.timcapt
    }
    #[doc = "0x878 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsectl(&self) -> &Lsectl {
        &self.lsectl
    }
    #[doc = "0x87c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsestart(&self) -> &Lsestart {
        &self.lsestart
    }
    #[doc = "0x880 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsebasesrca(&self) -> &Lsebasesrca {
        &self.lsebasesrca
    }
    #[doc = "0x884 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemodesrca(&self) -> &Lsemodesrca {
        &self.lsemodesrca
    }
    #[doc = "0x888 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsesubmodesrca(&self) -> &Lsesubmodesrca {
        &self.lsesubmodesrca
    }
    #[doc = "0x88c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsensrca(&self) -> &Lsensrca {
        &self.lsensrca
    }
    #[doc = "0x890 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemsrca(&self) -> &Lsemsrca {
        &self.lsemsrca
    }
    #[doc = "0x894 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lseelementsrca(&self) -> &Lseelementsrca {
        &self.lseelementsrca
    }
    #[doc = "0x898 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsestridesrca(&self) -> &Lsestridesrca {
        &self.lsestridesrca
    }
    #[doc = "0x89c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsebasedsta(&self) -> &Lsebasedsta {
        &self.lsebasedsta
    }
    #[doc = "0x8a0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemodedsta(&self) -> &Lsemodedsta {
        &self.lsemodedsta
    }
    #[doc = "0x8a4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsesubmodedsta(&self) -> &Lsesubmodedsta {
        &self.lsesubmodedsta
    }
    #[doc = "0x8a8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsendsta(&self) -> &Lsendsta {
        &self.lsendsta
    }
    #[doc = "0x8ac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemdsta(&self) -> &Lsemdsta {
        &self.lsemdsta
    }
    #[doc = "0x8b0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lseelementdsta(&self) -> &Lseelementdsta {
        &self.lseelementdsta
    }
    #[doc = "0x8b4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsestridedsta(&self) -> &Lsestridedsta {
        &self.lsestridedsta
    }
    #[doc = "0x8b8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsebasesrcb(&self) -> &Lsebasesrcb {
        &self.lsebasesrcb
    }
    #[doc = "0x8bc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemodesrcb(&self) -> &Lsemodesrcb {
        &self.lsemodesrcb
    }
    #[doc = "0x8c0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsesubmodesrcb(&self) -> &Lsesubmodesrcb {
        &self.lsesubmodesrcb
    }
    #[doc = "0x8c4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsensrcb(&self) -> &Lsensrcb {
        &self.lsensrcb
    }
    #[doc = "0x8c8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemsrcb(&self) -> &Lsemsrcb {
        &self.lsemsrcb
    }
    #[doc = "0x8cc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lseelementsrcb(&self) -> &Lseelementsrcb {
        &self.lseelementsrcb
    }
    #[doc = "0x8d0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsestridesrcb(&self) -> &Lsestridesrcb {
        &self.lsestridesrcb
    }
    #[doc = "0x8d4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsebasedstb(&self) -> &Lsebasedstb {
        &self.lsebasedstb
    }
    #[doc = "0x8d8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemodedstb(&self) -> &Lsemodedstb {
        &self.lsemodedstb
    }
    #[doc = "0x8dc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsesubmodedstb(&self) -> &Lsesubmodedstb {
        &self.lsesubmodedstb
    }
    #[doc = "0x8e0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsendstb(&self) -> &Lsendstb {
        &self.lsendstb
    }
    #[doc = "0x8e4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsemdstb(&self) -> &Lsemdstb {
        &self.lsemdstb
    }
    #[doc = "0x8e8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lseelementdstb(&self) -> &Lseelementdstb {
        &self.lseelementdstb
    }
    #[doc = "0x8ec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lsestridedstb(&self) -> &Lsestridedstb {
        &self.lsestridedstb
    }
    #[doc = "0x8f0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn xbar0(&self) -> &Xbar0 {
        &self.xbar0
    }
    #[doc = "0x8f4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn xbar1(&self) -> &Xbar1 {
        &self.xbar1
    }
    #[doc = "0x8f8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn xbar2(&self) -> &Xbar2 {
        &self.xbar2
    }
    #[doc = "0x8fc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn r2c(&self) -> &R2c {
        &self.r2c
    }
    #[doc = "0x900 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fmul0(&self) -> &Fmul0 {
        &self.fmul0
    }
    #[doc = "0x904 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fmul1(&self) -> &Fmul1 {
        &self.fmul1
    }
    #[doc = "0x908 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ucrd(&self) -> &Ucrd {
        &self.ucrd
    }
    #[doc = "0x90c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn addsub(&self) -> &Addsub {
        &self.addsub
    }
    #[doc = "0x910 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn addsubdecacc(&self) -> &Addsubdecacc {
        &self.addsubdecacc
    }
    #[doc = "0x914 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn addsubstat(&self) -> &Addsubstat {
        &self.addsubstat
    }
    #[doc = "0x918 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn maxmin(&self) -> &Maxmin {
        &self.maxmin
    }
    #[doc = "0x91c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn maxmindecacc(&self) -> &Maxmindecacc {
        &self.maxmindecacc
    }
    #[doc = "0x920 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn maxminindex(&self) -> &Maxminindex {
        &self.maxminindex
    }
    #[doc = "0x924 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fx2fp(&self) -> &Fx2fp {
        &self.fx2fp
    }
    #[doc = "0x928 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fx2fpr(&self) -> &Fx2fpr {
        &self.fx2fpr
    }
    #[doc = "0x92c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fx2fpconvr(&self) -> &Fx2fpconvr {
        &self.fx2fpconvr
    }
    #[doc = "0x930 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fdiv(&self) -> &Fdiv {
        &self.fdiv
    }
    #[doc = "0x934 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fdivstat(&self) -> &Fdivstat {
        &self.fdivstat
    }
    #[doc = "0xc00 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0xc04 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch1cmd(&self) -> &Ch1cmd {
        &self.ch1cmd
    }
    #[doc = "0xc08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch2cmd(&self) -> &Ch2cmd {
        &self.ch2cmd
    }
    #[doc = "0xc0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch3cmd(&self) -> &Ch3cmd {
        &self.ch3cmd
    }
    #[doc = "0xc14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch1par01(&self) -> &Ch1par01 {
        &self.ch1par01
    }
    #[doc = "0xc18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch2par01(&self) -> &Ch2par01 {
        &self.ch2par01
    }
    #[doc = "0xc1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch3par01(&self) -> &Ch3par01 {
        &self.ch3par01
    }
    #[doc = "0xc24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch1par23(&self) -> &Ch1par23 {
        &self.ch1par23
    }
    #[doc = "0xc28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch2par23(&self) -> &Ch2par23 {
        &self.ch2par23
    }
    #[doc = "0xc2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch3par23(&self) -> &Ch3par23 {
        &self.ch3par23
    }
}
#[doc = "DESC (r) register accessor: IP Description\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "IP Description"]
pub mod desc;
#[doc = "IMASK (rw) register accessor: Interrupt mask register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imask`]
module"]
#[doc(alias = "IMASK")]
pub type Imask = crate::Reg<imask::ImaskSpec>;
#[doc = "Interrupt mask register"]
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
#[doc = "IMCLR (w) register accessor: Interrupt mask clear register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imclr`]
module"]
#[doc(alias = "IMCLR")]
pub type Imclr = crate::Reg<imclr::ImclrSpec>;
#[doc = "Interrupt mask clear register"]
pub mod imclr;
#[doc = "ENABLE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`enable::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`enable::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@enable`]
module"]
#[doc(alias = "ENABLE")]
pub type Enable = crate::Reg<enable::EnableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod enable;
#[doc = "FWSRC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fwsrc`]
module"]
#[doc(alias = "FWSRC")]
pub type Fwsrc = crate::Reg<fwsrc::FwsrcSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fwsrc;
#[doc = "INIT (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`init::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@init`]
module"]
#[doc(alias = "INIT")]
pub type Init = crate::Reg<init::InitSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod init;
#[doc = "PDREQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pdreq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdreq`]
module"]
#[doc(alias = "PDREQ")]
pub type Pdreq = crate::Reg<pdreq::PdreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pdreq;
#[doc = "API (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`api::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`api::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@api`]
module"]
#[doc(alias = "API")]
pub type Api = crate::Reg<api::ApiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod api;
#[doc = "MSGBOX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`msgbox::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@msgbox`]
module"]
#[doc(alias = "MSGBOX")]
pub type Msgbox = crate::Reg<msgbox::MsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod msgbox;
#[doc = "CMDPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cmdpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar0`]
module"]
#[doc(alias = "CMDPAR0")]
pub type Cmdpar0 = crate::Reg<cmdpar0::Cmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar0;
#[doc = "CMDPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cmdpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar1`]
module"]
#[doc(alias = "CMDPAR1")]
pub type Cmdpar1 = crate::Reg<cmdpar1::Cmdpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar1;
#[doc = "CMDPAR2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cmdpar2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar2`]
module"]
#[doc(alias = "CMDPAR2")]
pub type Cmdpar2 = crate::Reg<cmdpar2::Cmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar2;
#[doc = "CMDPAR3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cmdpar3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar3`]
module"]
#[doc(alias = "CMDPAR3")]
pub type Cmdpar3 = crate::Reg<cmdpar3::Cmdpar3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar3;
#[doc = "CMDPAR4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cmdpar4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar4`]
module"]
#[doc(alias = "CMDPAR4")]
pub type Cmdpar4 = crate::Reg<cmdpar4::Cmdpar4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar4;
#[doc = "CMDPAR5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cmdpar5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar5`]
module"]
#[doc(alias = "CMDPAR5")]
pub type Cmdpar5 = crate::Reg<cmdpar5::Cmdpar5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar5;
#[doc = "STROBES (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strobes::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strobes`]
module"]
#[doc(alias = "STROBES")]
pub type Strobes = crate::Reg<strobes::StrobesSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strobes;
#[doc = "IRQ (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irq::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irq`]
module"]
#[doc(alias = "IRQ")]
pub type Irq = crate::Reg<irq::IrqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod irq;
#[doc = "EVT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt`]
module"]
#[doc(alias = "EVT")]
pub type Evt = crate::Reg<evt::EvtSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt;
#[doc = "EVTMSK (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk`]
module"]
#[doc(alias = "EVTMSK")]
pub type Evtmsk = crate::Reg<evtmsk::EvtmskSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk;
#[doc = "EVTCLR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr`]
module"]
#[doc(alias = "EVTCLR")]
pub type Evtclr = crate::Reg<evtclr::EvtclrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr;
#[doc = "GPO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpo`]
module"]
#[doc(alias = "GPO")]
pub type Gpo = crate::Reg<gpo::GpoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpo;
#[doc = "GPOE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoe::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoe::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoe`]
module"]
#[doc(alias = "GPOE")]
pub type Gpoe = crate::Reg<gpoe::GpoeSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoe;
#[doc = "GPI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpi`]
module"]
#[doc(alias = "GPI")]
pub type Gpi = crate::Reg<gpi::GpiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpi;
#[doc = "TRCCTL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcctl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcctl`]
module"]
#[doc(alias = "TRCCTL")]
pub type Trcctl = crate::Reg<trcctl::TrcctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcctl;
#[doc = "TRCSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcstat`]
module"]
#[doc(alias = "TRCSTAT")]
pub type Trcstat = crate::Reg<trcstat::TrcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcstat;
#[doc = "TRCCMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trccmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trccmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trccmd`]
module"]
#[doc(alias = "TRCCMD")]
pub type Trccmd = crate::Reg<trccmd::TrccmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trccmd;
#[doc = "TRCPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcpar0`]
module"]
#[doc(alias = "TRCPAR0")]
pub type Trcpar0 = crate::Reg<trcpar0::Trcpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcpar0;
#[doc = "TRCPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcpar1`]
module"]
#[doc(alias = "TRCPAR1")]
pub type Trcpar1 = crate::Reg<trcpar1::Trcpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcpar1;
#[doc = "TIMCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timctl`]
module"]
#[doc(alias = "TIMCTL")]
pub type Timctl = crate::Reg<timctl::TimctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timctl;
#[doc = "TIMINC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timinc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timinc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timinc`]
module"]
#[doc(alias = "TIMINC")]
pub type Timinc = crate::Reg<timinc::TimincSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timinc;
#[doc = "TIMPER (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timper::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timper::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timper`]
module"]
#[doc(alias = "TIMPER")]
pub type Timper = crate::Reg<timper::TimperSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timper;
#[doc = "TIMCNT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcnt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcnt`]
module"]
#[doc(alias = "TIMCNT")]
pub type Timcnt = crate::Reg<timcnt::TimcntSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcnt;
#[doc = "TIMCAPT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcapt`]
module"]
#[doc(alias = "TIMCAPT")]
pub type Timcapt = crate::Reg<timcapt::TimcaptSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcapt;
#[doc = "LSECTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsectl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsectl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsectl`]
module"]
#[doc(alias = "LSECTL")]
pub type Lsectl = crate::Reg<lsectl::LsectlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsectl;
#[doc = "LSESTART (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestart::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsestart`]
module"]
#[doc(alias = "LSESTART")]
pub type Lsestart = crate::Reg<lsestart::LsestartSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsestart;
#[doc = "LSEBASESRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsebasesrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsebasesrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsebasesrca`]
module"]
#[doc(alias = "LSEBASESRCA")]
pub type Lsebasesrca = crate::Reg<lsebasesrca::LsebasesrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsebasesrca;
#[doc = "LSEMODESRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemodesrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemodesrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemodesrca`]
module"]
#[doc(alias = "LSEMODESRCA")]
pub type Lsemodesrca = crate::Reg<lsemodesrca::LsemodesrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemodesrca;
#[doc = "LSESUBMODESRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsesubmodesrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsesubmodesrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsesubmodesrca`]
module"]
#[doc(alias = "LSESUBMODESRCA")]
pub type Lsesubmodesrca = crate::Reg<lsesubmodesrca::LsesubmodesrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsesubmodesrca;
#[doc = "LSENSRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsensrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsensrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsensrca`]
module"]
#[doc(alias = "LSENSRCA")]
pub type Lsensrca = crate::Reg<lsensrca::LsensrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsensrca;
#[doc = "LSEMSRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemsrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemsrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemsrca`]
module"]
#[doc(alias = "LSEMSRCA")]
pub type Lsemsrca = crate::Reg<lsemsrca::LsemsrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemsrca;
#[doc = "LSEELEMENTSRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lseelementsrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lseelementsrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lseelementsrca`]
module"]
#[doc(alias = "LSEELEMENTSRCA")]
pub type Lseelementsrca = crate::Reg<lseelementsrca::LseelementsrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lseelementsrca;
#[doc = "LSESTRIDESRCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsestridesrca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestridesrca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsestridesrca`]
module"]
#[doc(alias = "LSESTRIDESRCA")]
pub type Lsestridesrca = crate::Reg<lsestridesrca::LsestridesrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsestridesrca;
#[doc = "LSEBASEDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsebasedsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsebasedsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsebasedsta`]
module"]
#[doc(alias = "LSEBASEDSTA")]
pub type Lsebasedsta = crate::Reg<lsebasedsta::LsebasedstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsebasedsta;
#[doc = "LSEMODEDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemodedsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemodedsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemodedsta`]
module"]
#[doc(alias = "LSEMODEDSTA")]
pub type Lsemodedsta = crate::Reg<lsemodedsta::LsemodedstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemodedsta;
#[doc = "LSESUBMODEDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsesubmodedsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsesubmodedsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsesubmodedsta`]
module"]
#[doc(alias = "LSESUBMODEDSTA")]
pub type Lsesubmodedsta = crate::Reg<lsesubmodedsta::LsesubmodedstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsesubmodedsta;
#[doc = "LSENDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsendsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsendsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsendsta`]
module"]
#[doc(alias = "LSENDSTA")]
pub type Lsendsta = crate::Reg<lsendsta::LsendstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsendsta;
#[doc = "LSEMDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemdsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemdsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemdsta`]
module"]
#[doc(alias = "LSEMDSTA")]
pub type Lsemdsta = crate::Reg<lsemdsta::LsemdstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemdsta;
#[doc = "LSEELEMENTDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lseelementdsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lseelementdsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lseelementdsta`]
module"]
#[doc(alias = "LSEELEMENTDSTA")]
pub type Lseelementdsta = crate::Reg<lseelementdsta::LseelementdstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lseelementdsta;
#[doc = "LSESTRIDEDSTA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsestridedsta::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestridedsta::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsestridedsta`]
module"]
#[doc(alias = "LSESTRIDEDSTA")]
pub type Lsestridedsta = crate::Reg<lsestridedsta::LsestridedstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsestridedsta;
#[doc = "LSEBASESRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsebasesrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsebasesrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsebasesrcb`]
module"]
#[doc(alias = "LSEBASESRCB")]
pub type Lsebasesrcb = crate::Reg<lsebasesrcb::LsebasesrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsebasesrcb;
#[doc = "LSEMODESRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemodesrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemodesrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemodesrcb`]
module"]
#[doc(alias = "LSEMODESRCB")]
pub type Lsemodesrcb = crate::Reg<lsemodesrcb::LsemodesrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemodesrcb;
#[doc = "LSESUBMODESRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsesubmodesrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsesubmodesrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsesubmodesrcb`]
module"]
#[doc(alias = "LSESUBMODESRCB")]
pub type Lsesubmodesrcb = crate::Reg<lsesubmodesrcb::LsesubmodesrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsesubmodesrcb;
#[doc = "LSENSRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsensrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsensrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsensrcb`]
module"]
#[doc(alias = "LSENSRCB")]
pub type Lsensrcb = crate::Reg<lsensrcb::LsensrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsensrcb;
#[doc = "LSEMSRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemsrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemsrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemsrcb`]
module"]
#[doc(alias = "LSEMSRCB")]
pub type Lsemsrcb = crate::Reg<lsemsrcb::LsemsrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemsrcb;
#[doc = "LSEELEMENTSRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lseelementsrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lseelementsrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lseelementsrcb`]
module"]
#[doc(alias = "LSEELEMENTSRCB")]
pub type Lseelementsrcb = crate::Reg<lseelementsrcb::LseelementsrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lseelementsrcb;
#[doc = "LSESTRIDESRCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsestridesrcb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestridesrcb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsestridesrcb`]
module"]
#[doc(alias = "LSESTRIDESRCB")]
pub type Lsestridesrcb = crate::Reg<lsestridesrcb::LsestridesrcbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsestridesrcb;
#[doc = "LSEBASEDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsebasedstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsebasedstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsebasedstb`]
module"]
#[doc(alias = "LSEBASEDSTB")]
pub type Lsebasedstb = crate::Reg<lsebasedstb::LsebasedstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsebasedstb;
#[doc = "LSEMODEDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemodedstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemodedstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemodedstb`]
module"]
#[doc(alias = "LSEMODEDSTB")]
pub type Lsemodedstb = crate::Reg<lsemodedstb::LsemodedstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemodedstb;
#[doc = "LSESUBMODEDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsesubmodedstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsesubmodedstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsesubmodedstb`]
module"]
#[doc(alias = "LSESUBMODEDSTB")]
pub type Lsesubmodedstb = crate::Reg<lsesubmodedstb::LsesubmodedstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsesubmodedstb;
#[doc = "LSENDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsendstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsendstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsendstb`]
module"]
#[doc(alias = "LSENDSTB")]
pub type Lsendstb = crate::Reg<lsendstb::LsendstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsendstb;
#[doc = "LSEMDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemdstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemdstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsemdstb`]
module"]
#[doc(alias = "LSEMDSTB")]
pub type Lsemdstb = crate::Reg<lsemdstb::LsemdstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsemdstb;
#[doc = "LSEELEMENTDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lseelementdstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lseelementdstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lseelementdstb`]
module"]
#[doc(alias = "LSEELEMENTDSTB")]
pub type Lseelementdstb = crate::Reg<lseelementdstb::LseelementdstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lseelementdstb;
#[doc = "LSESTRIDEDSTB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsestridedstb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestridedstb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lsestridedstb`]
module"]
#[doc(alias = "LSESTRIDEDSTB")]
pub type Lsestridedstb = crate::Reg<lsestridedstb::LsestridedstbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lsestridedstb;
#[doc = "XBAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`xbar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`xbar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@xbar0`]
module"]
#[doc(alias = "XBAR0")]
pub type Xbar0 = crate::Reg<xbar0::Xbar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod xbar0;
#[doc = "XBAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`xbar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`xbar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@xbar1`]
module"]
#[doc(alias = "XBAR1")]
pub type Xbar1 = crate::Reg<xbar1::Xbar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod xbar1;
#[doc = "XBAR2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`xbar2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`xbar2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@xbar2`]
module"]
#[doc(alias = "XBAR2")]
pub type Xbar2 = crate::Reg<xbar2::Xbar2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod xbar2;
#[doc = "R2C (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`r2c::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`r2c::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@r2c`]
module"]
#[doc(alias = "R2C")]
pub type R2c = crate::Reg<r2c::R2cSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod r2c;
#[doc = "FMUL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fmul0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fmul0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmul0`]
module"]
#[doc(alias = "FMUL0")]
pub type Fmul0 = crate::Reg<fmul0::Fmul0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fmul0;
#[doc = "FMUL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fmul1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fmul1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmul1`]
module"]
#[doc(alias = "FMUL1")]
pub type Fmul1 = crate::Reg<fmul1::Fmul1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fmul1;
#[doc = "UCRD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ucrd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ucrd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ucrd`]
module"]
#[doc(alias = "UCRD")]
pub type Ucrd = crate::Reg<ucrd::UcrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ucrd;
#[doc = "ADDSUB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`addsub::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`addsub::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addsub`]
module"]
#[doc(alias = "ADDSUB")]
pub type Addsub = crate::Reg<addsub::AddsubSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod addsub;
#[doc = "ADDSUBDECACC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`addsubdecacc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`addsubdecacc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addsubdecacc`]
module"]
#[doc(alias = "ADDSUBDECACC")]
pub type Addsubdecacc = crate::Reg<addsubdecacc::AddsubdecaccSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod addsubdecacc;
#[doc = "ADDSUBSTAT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`addsubstat::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`addsubstat::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addsubstat`]
module"]
#[doc(alias = "ADDSUBSTAT")]
pub type Addsubstat = crate::Reg<addsubstat::AddsubstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod addsubstat;
#[doc = "MAXMIN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`maxmin::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`maxmin::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@maxmin`]
module"]
#[doc(alias = "MAXMIN")]
pub type Maxmin = crate::Reg<maxmin::MaxminSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod maxmin;
#[doc = "MAXMINDECACC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`maxmindecacc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`maxmindecacc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@maxmindecacc`]
module"]
#[doc(alias = "MAXMINDECACC")]
pub type Maxmindecacc = crate::Reg<maxmindecacc::MaxmindecaccSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod maxmindecacc;
#[doc = "MAXMININDEX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`maxminindex::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@maxminindex`]
module"]
#[doc(alias = "MAXMININDEX")]
pub type Maxminindex = crate::Reg<maxminindex::MaxminindexSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod maxminindex;
#[doc = "FX2FP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fx2fp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fx2fp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fx2fp`]
module"]
#[doc(alias = "FX2FP")]
pub type Fx2fp = crate::Reg<fx2fp::Fx2fpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fx2fp;
#[doc = "FX2FPR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fx2fpr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fx2fpr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fx2fpr`]
module"]
#[doc(alias = "FX2FPR")]
pub type Fx2fpr = crate::Reg<fx2fpr::Fx2fprSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fx2fpr;
#[doc = "FX2FPCONVR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fx2fpconvr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fx2fpconvr`]
module"]
#[doc(alias = "FX2FPCONVR")]
pub type Fx2fpconvr = crate::Reg<fx2fpconvr::Fx2fpconvrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fx2fpconvr;
#[doc = "FDIV (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdiv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fdiv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fdiv`]
module"]
#[doc(alias = "FDIV")]
pub type Fdiv = crate::Reg<fdiv::FdivSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fdiv;
#[doc = "FDIVSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdivstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fdivstat`]
module"]
#[doc(alias = "FDIVSTAT")]
pub type Fdivstat = crate::Reg<fdivstat::FdivstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fdivstat;
#[doc = "CFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
#[doc(alias = "CFG")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cfg;
#[doc = "CH1CMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1cmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch1cmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1cmd`]
module"]
#[doc(alias = "CH1CMD")]
pub type Ch1cmd = crate::Reg<ch1cmd::Ch1cmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch1cmd;
#[doc = "CH2CMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2cmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2cmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2cmd`]
module"]
#[doc(alias = "CH2CMD")]
pub type Ch2cmd = crate::Reg<ch2cmd::Ch2cmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch2cmd;
#[doc = "CH3CMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3cmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3cmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3cmd`]
module"]
#[doc(alias = "CH3CMD")]
pub type Ch3cmd = crate::Reg<ch3cmd::Ch3cmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch3cmd;
#[doc = "CH1PAR01 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1par01::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch1par01::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1par01`]
module"]
#[doc(alias = "CH1PAR01")]
pub type Ch1par01 = crate::Reg<ch1par01::Ch1par01Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch1par01;
#[doc = "CH2PAR01 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2par01::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2par01::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2par01`]
module"]
#[doc(alias = "CH2PAR01")]
pub type Ch2par01 = crate::Reg<ch2par01::Ch2par01Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch2par01;
#[doc = "CH3PAR01 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3par01::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3par01::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3par01`]
module"]
#[doc(alias = "CH3PAR01")]
pub type Ch3par01 = crate::Reg<ch3par01::Ch3par01Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch3par01;
#[doc = "CH1PAR23 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1par23::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch1par23::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1par23`]
module"]
#[doc(alias = "CH1PAR23")]
pub type Ch1par23 = crate::Reg<ch1par23::Ch1par23Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch1par23;
#[doc = "CH2PAR23 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2par23::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2par23::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2par23`]
module"]
#[doc(alias = "CH2PAR23")]
pub type Ch2par23 = crate::Reg<ch2par23::Ch2par23Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch2par23;
#[doc = "CH3PAR23 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3par23::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3par23::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3par23`]
module"]
#[doc(alias = "CH3PAR23")]
pub type Ch3par23 = crate::Reg<ch3par23::Ch3par23Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch3par23;
