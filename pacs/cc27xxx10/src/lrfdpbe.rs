#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    enable: Enable,
    fwsrc: Fwsrc,
    init: Init,
    strobes0: Strobes0,
    irq: Irq,
    evt0: Evt0,
    evt1: Evt1,
    evtmsk0: Evtmsk0,
    evtmsk1: Evtmsk1,
    evtclr0: Evtclr0,
    evtclr1: Evtclr1,
    pdreq: Pdreq,
    api: Api,
    mcedatout0: Mcedatout0,
    mcedatin0: Mcedatin0,
    mcecmdout: Mcecmdout,
    mcecmdin: Mcecmdin,
    mdmapi: Mdmapi,
    mdmmsgbox: Mdmmsgbox,
    freq: Freq,
    mdmlqi: Mdmlqi,
    rfedatout0: Rfedatout0,
    rfedatin0: Rfedatin0,
    rfecmdout: Rfecmdout,
    rfecmdin: Rfecmdin,
    rfeapi: Rfeapi,
    rfecmdpar0: Rfecmdpar0,
    rfecmdpar1: Rfecmdpar1,
    rfemsgbox: Rfemsgbox,
    rferssi: Rferssi,
    rferssimax: Rferssimax,
    rferfgain: Rferfgain,
    mdmsyncal: Mdmsyncal,
    mdmsyncah: Mdmsyncah,
    mdmsyncbl: Mdmsyncbl,
    mdmsyncbh: Mdmsyncbh,
    mdmcmdpar0: Mdmcmdpar0,
    mdmcmdpar1: Mdmcmdpar1,
    mdmcmdpar2: Mdmcmdpar2,
    rfedatin1: Rfedatin1,
    poly0l: Poly0l,
    poly0h: Poly0h,
    poly1l: Poly1l,
    poly1h: Poly1h,
    phacfg: Phacfg,
    fcfg0: Fcfg0,
    fcfg1: Fcfg1,
    fcfg2: Fcfg2,
    fcfg3: Fcfg3,
    fcfg4: Fcfg4,
    fcfg5: Fcfg5,
    rxfwbthrs: Rxfwbthrs,
    rxfrbthrs: Rxfrbthrs,
    txfwbthrs: Txfwbthrs,
    txfrbthrs: Txfrbthrs,
    timctl: Timctl,
    timpre: Timpre,
    timper0: Timper0,
    timper1: Timper1,
    timcapt0: Timcapt0,
    timcapt1: Timcapt1,
    trcctl: Trcctl,
    trcstat: Trcstat,
    trccmd: Trccmd,
    trcpar0: Trcpar0,
    trcpar1: Trcpar1,
    gpoctrl: Gpoctrl,
    mdmfwr: Mdmfwr,
    mdmfrd: Mdmfrd,
    mdmfwrctl: Mdmfwrctl,
    mdmfrdctl: Mdmfrdctl,
    mdmfcfg: Mdmfcfg,
    mdmfsta: Mdmfsta,
    phasta: Phasta,
    lfsr0l: Lfsr0l,
    lfsr0h: Lfsr0h,
    lfsr0brl: Lfsr0brl,
    lfsr0brh: Lfsr0brh,
    lfsr1l: Lfsr1l,
    lfsr1h: Lfsr1h,
    lfsr1brl: Lfsr1brl,
    lfsr1brh: Lfsr1brh,
    lfsr0inl: Lfsr0inl,
    lfsr0n: Lfsr0n,
    lfsr0inm: Lfsr0inm,
    phaout0: Phaout0,
    lfsr1inl: Lfsr1inl,
    lfsr1n: Lfsr1n,
    lfsr1inm: Lfsr1inm,
    phaout0br: Phaout0br,
    dividendl: Dividendl,
    dividendh: Dividendh,
    divisorl: Divisorl,
    divisorh: Divisorh,
    quotientl: Quotientl,
    quotienth: Quotienth,
    systim0l: Systim0l,
    systim0h: Systim0h,
    systim1l: Systim1l,
    systim1h: Systim1h,
    systim2l: Systim2l,
    systim2h: Systim2h,
    gpi: Gpi,
    divsta: Divsta,
    fcmd: Fcmd,
    fstat: Fstat,
    rxfwp: Rxfwp,
    rxfrp: Rxfrp,
    rxfswp: Rxfswp,
    rxfsrp: Rxfsrp,
    txfwp: Txfwp,
    txfrp: Txfrp,
    txfswp: Txfswp,
    txfsrp: Txfsrp,
    rxfwritable: Rxfwritable,
    rxfreadable: Rxfreadable,
    txfwritable: Txfwritable,
    txfreadable: Txfreadable,
    rxfbrd: Rxfbrd,
    rxfbwr: Rxfbwr,
    txfbrd: Txfbrd,
    txfbwr: Txfbwr,
    rxfhrd: Rxfhrd,
    rxfhwr: Rxfhwr,
    txfhrd: Txfhrd,
    txfhwr: Txfhwr,
    mcedatin1: Mcedatin1,
}
impl RegisterBlock {
    #[doc = "0x00 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn enable(&self) -> &Enable {
        &self.enable
    }
    #[doc = "0x04 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fwsrc(&self) -> &Fwsrc {
        &self.fwsrc
    }
    #[doc = "0x08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn init(&self) -> &Init {
        &self.init
    }
    #[doc = "0x0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strobes0(&self) -> &Strobes0 {
        &self.strobes0
    }
    #[doc = "0x10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn irq(&self) -> &Irq {
        &self.irq
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt0(&self) -> &Evt0 {
        &self.evt0
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt1(&self) -> &Evt1 {
        &self.evt1
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk0(&self) -> &Evtmsk0 {
        &self.evtmsk0
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk1(&self) -> &Evtmsk1 {
        &self.evtmsk1
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr0(&self) -> &Evtclr0 {
        &self.evtclr0
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr1(&self) -> &Evtclr1 {
        &self.evtclr1
    }
    #[doc = "0x2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pdreq(&self) -> &Pdreq {
        &self.pdreq
    }
    #[doc = "0x30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn api(&self) -> &Api {
        &self.api
    }
    #[doc = "0x34 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatout0(&self) -> &Mcedatout0 {
        &self.mcedatout0
    }
    #[doc = "0x38 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatin0(&self) -> &Mcedatin0 {
        &self.mcedatin0
    }
    #[doc = "0x3c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcecmdout(&self) -> &Mcecmdout {
        &self.mcecmdout
    }
    #[doc = "0x40 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcecmdin(&self) -> &Mcecmdin {
        &self.mcecmdin
    }
    #[doc = "0x44 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmapi(&self) -> &Mdmapi {
        &self.mdmapi
    }
    #[doc = "0x48 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmmsgbox(&self) -> &Mdmmsgbox {
        &self.mdmmsgbox
    }
    #[doc = "0x4c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn freq(&self) -> &Freq {
        &self.freq
    }
    #[doc = "0x50 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmlqi(&self) -> &Mdmlqi {
        &self.mdmlqi
    }
    #[doc = "0x54 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatout0(&self) -> &Rfedatout0 {
        &self.rfedatout0
    }
    #[doc = "0x58 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatin0(&self) -> &Rfedatin0 {
        &self.rfedatin0
    }
    #[doc = "0x5c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdout(&self) -> &Rfecmdout {
        &self.rfecmdout
    }
    #[doc = "0x60 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdin(&self) -> &Rfecmdin {
        &self.rfecmdin
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfeapi(&self) -> &Rfeapi {
        &self.rfeapi
    }
    #[doc = "0x68 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdpar0(&self) -> &Rfecmdpar0 {
        &self.rfecmdpar0
    }
    #[doc = "0x6c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdpar1(&self) -> &Rfecmdpar1 {
        &self.rfecmdpar1
    }
    #[doc = "0x70 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfemsgbox(&self) -> &Rfemsgbox {
        &self.rfemsgbox
    }
    #[doc = "0x74 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rferssi(&self) -> &Rferssi {
        &self.rferssi
    }
    #[doc = "0x78 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rferssimax(&self) -> &Rferssimax {
        &self.rferssimax
    }
    #[doc = "0x7c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rferfgain(&self) -> &Rferfgain {
        &self.rferfgain
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmsyncal(&self) -> &Mdmsyncal {
        &self.mdmsyncal
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmsyncah(&self) -> &Mdmsyncah {
        &self.mdmsyncah
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmsyncbl(&self) -> &Mdmsyncbl {
        &self.mdmsyncbl
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmsyncbh(&self) -> &Mdmsyncbh {
        &self.mdmsyncbh
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmcmdpar0(&self) -> &Mdmcmdpar0 {
        &self.mdmcmdpar0
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmcmdpar1(&self) -> &Mdmcmdpar1 {
        &self.mdmcmdpar1
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmcmdpar2(&self) -> &Mdmcmdpar2 {
        &self.mdmcmdpar2
    }
    #[doc = "0x9c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatin1(&self) -> &Rfedatin1 {
        &self.rfedatin1
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn poly0l(&self) -> &Poly0l {
        &self.poly0l
    }
    #[doc = "0xa4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn poly0h(&self) -> &Poly0h {
        &self.poly0h
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn poly1l(&self) -> &Poly1l {
        &self.poly1l
    }
    #[doc = "0xac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn poly1h(&self) -> &Poly1h {
        &self.poly1h
    }
    #[doc = "0xb0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phacfg(&self) -> &Phacfg {
        &self.phacfg
    }
    #[doc = "0xb4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg0(&self) -> &Fcfg0 {
        &self.fcfg0
    }
    #[doc = "0xb8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg1(&self) -> &Fcfg1 {
        &self.fcfg1
    }
    #[doc = "0xbc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg2(&self) -> &Fcfg2 {
        &self.fcfg2
    }
    #[doc = "0xc0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg3(&self) -> &Fcfg3 {
        &self.fcfg3
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg4(&self) -> &Fcfg4 {
        &self.fcfg4
    }
    #[doc = "0xc8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg5(&self) -> &Fcfg5 {
        &self.fcfg5
    }
    #[doc = "0xcc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfwbthrs(&self) -> &Rxfwbthrs {
        &self.rxfwbthrs
    }
    #[doc = "0xd0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfrbthrs(&self) -> &Rxfrbthrs {
        &self.rxfrbthrs
    }
    #[doc = "0xd4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfwbthrs(&self) -> &Txfwbthrs {
        &self.txfwbthrs
    }
    #[doc = "0xd8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfrbthrs(&self) -> &Txfrbthrs {
        &self.txfrbthrs
    }
    #[doc = "0xdc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl(&self) -> &Timctl {
        &self.timctl
    }
    #[doc = "0xe0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timpre(&self) -> &Timpre {
        &self.timpre
    }
    #[doc = "0xe4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper0(&self) -> &Timper0 {
        &self.timper0
    }
    #[doc = "0xe8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper1(&self) -> &Timper1 {
        &self.timper1
    }
    #[doc = "0xec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt0(&self) -> &Timcapt0 {
        &self.timcapt0
    }
    #[doc = "0xf0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt1(&self) -> &Timcapt1 {
        &self.timcapt1
    }
    #[doc = "0xf4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcctl(&self) -> &Trcctl {
        &self.trcctl
    }
    #[doc = "0xf8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcstat(&self) -> &Trcstat {
        &self.trcstat
    }
    #[doc = "0xfc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trccmd(&self) -> &Trccmd {
        &self.trccmd
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar0(&self) -> &Trcpar0 {
        &self.trcpar0
    }
    #[doc = "0x104 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar1(&self) -> &Trcpar1 {
        &self.trcpar1
    }
    #[doc = "0x108 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctrl(&self) -> &Gpoctrl {
        &self.gpoctrl
    }
    #[doc = "0x10c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfwr(&self) -> &Mdmfwr {
        &self.mdmfwr
    }
    #[doc = "0x110 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfrd(&self) -> &Mdmfrd {
        &self.mdmfrd
    }
    #[doc = "0x114 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfwrctl(&self) -> &Mdmfwrctl {
        &self.mdmfwrctl
    }
    #[doc = "0x118 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfrdctl(&self) -> &Mdmfrdctl {
        &self.mdmfrdctl
    }
    #[doc = "0x11c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfcfg(&self) -> &Mdmfcfg {
        &self.mdmfcfg
    }
    #[doc = "0x120 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfsta(&self) -> &Mdmfsta {
        &self.mdmfsta
    }
    #[doc = "0x124 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phasta(&self) -> &Phasta {
        &self.phasta
    }
    #[doc = "0x128 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0l(&self) -> &Lfsr0l {
        &self.lfsr0l
    }
    #[doc = "0x12c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0h(&self) -> &Lfsr0h {
        &self.lfsr0h
    }
    #[doc = "0x130 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0brl(&self) -> &Lfsr0brl {
        &self.lfsr0brl
    }
    #[doc = "0x134 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0brh(&self) -> &Lfsr0brh {
        &self.lfsr0brh
    }
    #[doc = "0x138 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1l(&self) -> &Lfsr1l {
        &self.lfsr1l
    }
    #[doc = "0x13c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1h(&self) -> &Lfsr1h {
        &self.lfsr1h
    }
    #[doc = "0x140 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1brl(&self) -> &Lfsr1brl {
        &self.lfsr1brl
    }
    #[doc = "0x144 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1brh(&self) -> &Lfsr1brh {
        &self.lfsr1brh
    }
    #[doc = "0x148 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0inl(&self) -> &Lfsr0inl {
        &self.lfsr0inl
    }
    #[doc = "0x14c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0n(&self) -> &Lfsr0n {
        &self.lfsr0n
    }
    #[doc = "0x150 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0inm(&self) -> &Lfsr0inm {
        &self.lfsr0inm
    }
    #[doc = "0x154 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phaout0(&self) -> &Phaout0 {
        &self.phaout0
    }
    #[doc = "0x158 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1inl(&self) -> &Lfsr1inl {
        &self.lfsr1inl
    }
    #[doc = "0x15c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1n(&self) -> &Lfsr1n {
        &self.lfsr1n
    }
    #[doc = "0x160 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1inm(&self) -> &Lfsr1inm {
        &self.lfsr1inm
    }
    #[doc = "0x164 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phaout0br(&self) -> &Phaout0br {
        &self.phaout0br
    }
    #[doc = "0x168 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dividendl(&self) -> &Dividendl {
        &self.dividendl
    }
    #[doc = "0x16c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dividendh(&self) -> &Dividendh {
        &self.dividendh
    }
    #[doc = "0x170 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divisorl(&self) -> &Divisorl {
        &self.divisorl
    }
    #[doc = "0x174 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divisorh(&self) -> &Divisorh {
        &self.divisorh
    }
    #[doc = "0x178 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn quotientl(&self) -> &Quotientl {
        &self.quotientl
    }
    #[doc = "0x17c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn quotienth(&self) -> &Quotienth {
        &self.quotienth
    }
    #[doc = "0x180 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim0l(&self) -> &Systim0l {
        &self.systim0l
    }
    #[doc = "0x184 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim0h(&self) -> &Systim0h {
        &self.systim0h
    }
    #[doc = "0x188 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim1l(&self) -> &Systim1l {
        &self.systim1l
    }
    #[doc = "0x18c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim1h(&self) -> &Systim1h {
        &self.systim1h
    }
    #[doc = "0x190 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim2l(&self) -> &Systim2l {
        &self.systim2l
    }
    #[doc = "0x194 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim2h(&self) -> &Systim2h {
        &self.systim2h
    }
    #[doc = "0x198 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpi(&self) -> &Gpi {
        &self.gpi
    }
    #[doc = "0x19c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divsta(&self) -> &Divsta {
        &self.divsta
    }
    #[doc = "0x1a0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcmd(&self) -> &Fcmd {
        &self.fcmd
    }
    #[doc = "0x1a4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fstat(&self) -> &Fstat {
        &self.fstat
    }
    #[doc = "0x1a8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfwp(&self) -> &Rxfwp {
        &self.rxfwp
    }
    #[doc = "0x1ac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfrp(&self) -> &Rxfrp {
        &self.rxfrp
    }
    #[doc = "0x1b0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfswp(&self) -> &Rxfswp {
        &self.rxfswp
    }
    #[doc = "0x1b4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfsrp(&self) -> &Rxfsrp {
        &self.rxfsrp
    }
    #[doc = "0x1b8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfwp(&self) -> &Txfwp {
        &self.txfwp
    }
    #[doc = "0x1bc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfrp(&self) -> &Txfrp {
        &self.txfrp
    }
    #[doc = "0x1c0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfswp(&self) -> &Txfswp {
        &self.txfswp
    }
    #[doc = "0x1c4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfsrp(&self) -> &Txfsrp {
        &self.txfsrp
    }
    #[doc = "0x1c8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfwritable(&self) -> &Rxfwritable {
        &self.rxfwritable
    }
    #[doc = "0x1cc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfreadable(&self) -> &Rxfreadable {
        &self.rxfreadable
    }
    #[doc = "0x1d0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfwritable(&self) -> &Txfwritable {
        &self.txfwritable
    }
    #[doc = "0x1d4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfreadable(&self) -> &Txfreadable {
        &self.txfreadable
    }
    #[doc = "0x1d8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfbrd(&self) -> &Rxfbrd {
        &self.rxfbrd
    }
    #[doc = "0x1dc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfbwr(&self) -> &Rxfbwr {
        &self.rxfbwr
    }
    #[doc = "0x1e0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfbrd(&self) -> &Txfbrd {
        &self.txfbrd
    }
    #[doc = "0x1e4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfbwr(&self) -> &Txfbwr {
        &self.txfbwr
    }
    #[doc = "0x1e8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfhrd(&self) -> &Rxfhrd {
        &self.rxfhrd
    }
    #[doc = "0x1ec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfhwr(&self) -> &Rxfhwr {
        &self.rxfhwr
    }
    #[doc = "0x1f0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfhrd(&self) -> &Txfhrd {
        &self.txfhrd
    }
    #[doc = "0x1f4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfhwr(&self) -> &Txfhwr {
        &self.txfhwr
    }
    #[doc = "0x1f8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatin1(&self) -> &Mcedatin1 {
        &self.mcedatin1
    }
}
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
#[doc = "STROBES0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strobes0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strobes0`]
module"]
#[doc(alias = "STROBES0")]
pub type Strobes0 = crate::Reg<strobes0::Strobes0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strobes0;
#[doc = "IRQ (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irq::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irq`]
module"]
#[doc(alias = "IRQ")]
pub type Irq = crate::Reg<irq::IrqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod irq;
#[doc = "EVT0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt0`]
module"]
#[doc(alias = "EVT0")]
pub type Evt0 = crate::Reg<evt0::Evt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt0;
#[doc = "EVT1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt1`]
module"]
#[doc(alias = "EVT1")]
pub type Evt1 = crate::Reg<evt1::Evt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt1;
#[doc = "EVTMSK0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk0`]
module"]
#[doc(alias = "EVTMSK0")]
pub type Evtmsk0 = crate::Reg<evtmsk0::Evtmsk0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk0;
#[doc = "EVTMSK1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk1`]
module"]
#[doc(alias = "EVTMSK1")]
pub type Evtmsk1 = crate::Reg<evtmsk1::Evtmsk1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk1;
#[doc = "EVTCLR0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr0`]
module"]
#[doc(alias = "EVTCLR0")]
pub type Evtclr0 = crate::Reg<evtclr0::Evtclr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr0;
#[doc = "EVTCLR1 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr1`]
module"]
#[doc(alias = "EVTCLR1")]
pub type Evtclr1 = crate::Reg<evtclr1::Evtclr1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr1;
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
#[doc = "MCEDATOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcedatout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcedatout0`]
module"]
#[doc(alias = "MCEDATOUT0")]
pub type Mcedatout0 = crate::Reg<mcedatout0::Mcedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcedatout0;
#[doc = "MCEDATIN0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatin0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcedatin0`]
module"]
#[doc(alias = "MCEDATIN0")]
pub type Mcedatin0 = crate::Reg<mcedatin0::Mcedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcedatin0;
#[doc = "MCECMDOUT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcecmdout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcecmdout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcecmdout`]
module"]
#[doc(alias = "MCECMDOUT")]
pub type Mcecmdout = crate::Reg<mcecmdout::McecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcecmdout;
#[doc = "MCECMDIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcecmdin::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcecmdin`]
module"]
#[doc(alias = "MCECMDIN")]
pub type Mcecmdin = crate::Reg<mcecmdin::McecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcecmdin;
#[doc = "MDMAPI (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmapi::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmapi::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmapi`]
module"]
#[doc(alias = "MDMAPI")]
pub type Mdmapi = crate::Reg<mdmapi::MdmapiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmapi;
#[doc = "MDMMSGBOX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmmsgbox::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmmsgbox`]
module"]
#[doc(alias = "MDMMSGBOX")]
pub type Mdmmsgbox = crate::Reg<mdmmsgbox::MdmmsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmmsgbox;
#[doc = "FREQ (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`freq::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq`]
module"]
#[doc(alias = "FREQ")]
pub type Freq = crate::Reg<freq::FreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod freq;
#[doc = "MDMLQI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmlqi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmlqi`]
module"]
#[doc(alias = "MDMLQI")]
pub type Mdmlqi = crate::Reg<mdmlqi::MdmlqiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmlqi;
#[doc = "RFEDATOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfedatout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfedatout0`]
module"]
#[doc(alias = "RFEDATOUT0")]
pub type Rfedatout0 = crate::Reg<rfedatout0::Rfedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfedatout0;
#[doc = "RFEDATIN0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatin0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfedatin0`]
module"]
#[doc(alias = "RFEDATIN0")]
pub type Rfedatin0 = crate::Reg<rfedatin0::Rfedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfedatin0;
#[doc = "RFECMDOUT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdout`]
module"]
#[doc(alias = "RFECMDOUT")]
pub type Rfecmdout = crate::Reg<rfecmdout::RfecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdout;
#[doc = "RFECMDIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdin::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdin`]
module"]
#[doc(alias = "RFECMDIN")]
pub type Rfecmdin = crate::Reg<rfecmdin::RfecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdin;
#[doc = "RFEAPI (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfeapi::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfeapi::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfeapi`]
module"]
#[doc(alias = "RFEAPI")]
pub type Rfeapi = crate::Reg<rfeapi::RfeapiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfeapi;
#[doc = "RFECMDPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdpar0`]
module"]
#[doc(alias = "RFECMDPAR0")]
pub type Rfecmdpar0 = crate::Reg<rfecmdpar0::Rfecmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdpar0;
#[doc = "RFECMDPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdpar1`]
module"]
#[doc(alias = "RFECMDPAR1")]
pub type Rfecmdpar1 = crate::Reg<rfecmdpar1::Rfecmdpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdpar1;
#[doc = "RFEMSGBOX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfemsgbox::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfemsgbox`]
module"]
#[doc(alias = "RFEMSGBOX")]
pub type Rfemsgbox = crate::Reg<rfemsgbox::RfemsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfemsgbox;
#[doc = "RFERSSI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferssi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rferssi`]
module"]
#[doc(alias = "RFERSSI")]
pub type Rferssi = crate::Reg<rferssi::RferssiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rferssi;
#[doc = "RFERSSIMAX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferssimax::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rferssimax`]
module"]
#[doc(alias = "RFERSSIMAX")]
pub type Rferssimax = crate::Reg<rferssimax::RferssimaxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rferssimax;
#[doc = "RFERFGAIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferfgain::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rferfgain`]
module"]
#[doc(alias = "RFERFGAIN")]
pub type Rferfgain = crate::Reg<rferfgain::RferfgainSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rferfgain;
#[doc = "MDMSYNCAL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncal::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncal::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmsyncal`]
module"]
#[doc(alias = "MDMSYNCAL")]
pub type Mdmsyncal = crate::Reg<mdmsyncal::MdmsyncalSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmsyncal;
#[doc = "MDMSYNCAH (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncah::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncah::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmsyncah`]
module"]
#[doc(alias = "MDMSYNCAH")]
pub type Mdmsyncah = crate::Reg<mdmsyncah::MdmsyncahSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmsyncah;
#[doc = "MDMSYNCBL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncbl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncbl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmsyncbl`]
module"]
#[doc(alias = "MDMSYNCBL")]
pub type Mdmsyncbl = crate::Reg<mdmsyncbl::MdmsyncblSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmsyncbl;
#[doc = "MDMSYNCBH (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncbh::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncbh::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmsyncbh`]
module"]
#[doc(alias = "MDMSYNCBH")]
pub type Mdmsyncbh = crate::Reg<mdmsyncbh::MdmsyncbhSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmsyncbh;
#[doc = "MDMCMDPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmcmdpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmcmdpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmcmdpar0`]
module"]
#[doc(alias = "MDMCMDPAR0")]
pub type Mdmcmdpar0 = crate::Reg<mdmcmdpar0::Mdmcmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmcmdpar0;
#[doc = "MDMCMDPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmcmdpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmcmdpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmcmdpar1`]
module"]
#[doc(alias = "MDMCMDPAR1")]
pub type Mdmcmdpar1 = crate::Reg<mdmcmdpar1::Mdmcmdpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmcmdpar1;
#[doc = "MDMCMDPAR2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmcmdpar2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmcmdpar2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmcmdpar2`]
module"]
#[doc(alias = "MDMCMDPAR2")]
pub type Mdmcmdpar2 = crate::Reg<mdmcmdpar2::Mdmcmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmcmdpar2;
#[doc = "RFEDATIN1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatin1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfedatin1`]
module"]
#[doc(alias = "RFEDATIN1")]
pub type Rfedatin1 = crate::Reg<rfedatin1::Rfedatin1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfedatin1;
#[doc = "POLY0L (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`poly0l::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`poly0l::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@poly0l`]
module"]
#[doc(alias = "POLY0L")]
pub type Poly0l = crate::Reg<poly0l::Poly0lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod poly0l;
#[doc = "POLY0H (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`poly0h::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`poly0h::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@poly0h`]
module"]
#[doc(alias = "POLY0H")]
pub type Poly0h = crate::Reg<poly0h::Poly0hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod poly0h;
#[doc = "POLY1L (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`poly1l::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`poly1l::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@poly1l`]
module"]
#[doc(alias = "POLY1L")]
pub type Poly1l = crate::Reg<poly1l::Poly1lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod poly1l;
#[doc = "POLY1H (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`poly1h::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`poly1h::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@poly1h`]
module"]
#[doc(alias = "POLY1H")]
pub type Poly1h = crate::Reg<poly1h::Poly1hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod poly1h;
#[doc = "PHACFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phacfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phacfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phacfg`]
module"]
#[doc(alias = "PHACFG")]
pub type Phacfg = crate::Reg<phacfg::PhacfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phacfg;
#[doc = "FCFG0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg0`]
module"]
#[doc(alias = "FCFG0")]
pub type Fcfg0 = crate::Reg<fcfg0::Fcfg0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg0;
#[doc = "FCFG1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg1`]
module"]
#[doc(alias = "FCFG1")]
pub type Fcfg1 = crate::Reg<fcfg1::Fcfg1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg1;
#[doc = "FCFG2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg2`]
module"]
#[doc(alias = "FCFG2")]
pub type Fcfg2 = crate::Reg<fcfg2::Fcfg2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg2;
#[doc = "FCFG3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg3`]
module"]
#[doc(alias = "FCFG3")]
pub type Fcfg3 = crate::Reg<fcfg3::Fcfg3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg3;
#[doc = "FCFG4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg4`]
module"]
#[doc(alias = "FCFG4")]
pub type Fcfg4 = crate::Reg<fcfg4::Fcfg4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg4;
#[doc = "FCFG5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg5`]
module"]
#[doc(alias = "FCFG5")]
pub type Fcfg5 = crate::Reg<fcfg5::Fcfg5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg5;
#[doc = "RXFWBTHRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfwbthrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfwbthrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfwbthrs`]
module"]
#[doc(alias = "RXFWBTHRS")]
pub type Rxfwbthrs = crate::Reg<rxfwbthrs::RxfwbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfwbthrs;
#[doc = "RXFRBTHRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfrbthrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfrbthrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfrbthrs`]
module"]
#[doc(alias = "RXFRBTHRS")]
pub type Rxfrbthrs = crate::Reg<rxfrbthrs::RxfrbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfrbthrs;
#[doc = "TXFWBTHRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwbthrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfwbthrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfwbthrs`]
module"]
#[doc(alias = "TXFWBTHRS")]
pub type Txfwbthrs = crate::Reg<txfwbthrs::TxfwbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfwbthrs;
#[doc = "TXFRBTHRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfrbthrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfrbthrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfrbthrs`]
module"]
#[doc(alias = "TXFRBTHRS")]
pub type Txfrbthrs = crate::Reg<txfrbthrs::TxfrbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfrbthrs;
#[doc = "TIMCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timctl`]
module"]
#[doc(alias = "TIMCTL")]
pub type Timctl = crate::Reg<timctl::TimctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timctl;
#[doc = "TIMPRE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timpre::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timpre::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timpre`]
module"]
#[doc(alias = "TIMPRE")]
pub type Timpre = crate::Reg<timpre::TimpreSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timpre;
#[doc = "TIMPER0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timper0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timper0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timper0`]
module"]
#[doc(alias = "TIMPER0")]
pub type Timper0 = crate::Reg<timper0::Timper0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timper0;
#[doc = "TIMPER1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timper1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timper1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timper1`]
module"]
#[doc(alias = "TIMPER1")]
pub type Timper1 = crate::Reg<timper1::Timper1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timper1;
#[doc = "TIMCAPT0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcapt0`]
module"]
#[doc(alias = "TIMCAPT0")]
pub type Timcapt0 = crate::Reg<timcapt0::Timcapt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcapt0;
#[doc = "TIMCAPT1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcapt1`]
module"]
#[doc(alias = "TIMCAPT1")]
pub type Timcapt1 = crate::Reg<timcapt1::Timcapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcapt1;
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
#[doc = "GPOCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctrl`]
module"]
#[doc(alias = "GPOCTRL")]
pub type Gpoctrl = crate::Reg<gpoctrl::GpoctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctrl;
#[doc = "MDMFWR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfwr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfwr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfwr`]
module"]
#[doc(alias = "MDMFWR")]
pub type Mdmfwr = crate::Reg<mdmfwr::MdmfwrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfwr;
#[doc = "MDMFRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfrd`]
module"]
#[doc(alias = "MDMFRD")]
pub type Mdmfrd = crate::Reg<mdmfrd::MdmfrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfrd;
#[doc = "MDMFWRCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfwrctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfwrctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfwrctl`]
module"]
#[doc(alias = "MDMFWRCTL")]
pub type Mdmfwrctl = crate::Reg<mdmfwrctl::MdmfwrctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfwrctl;
#[doc = "MDMFRDCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfrdctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfrdctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfrdctl`]
module"]
#[doc(alias = "MDMFRDCTL")]
pub type Mdmfrdctl = crate::Reg<mdmfrdctl::MdmfrdctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfrdctl;
#[doc = "MDMFCFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfcfg`]
module"]
#[doc(alias = "MDMFCFG")]
pub type Mdmfcfg = crate::Reg<mdmfcfg::MdmfcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfcfg;
#[doc = "MDMFSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfsta`]
module"]
#[doc(alias = "MDMFSTA")]
pub type Mdmfsta = crate::Reg<mdmfsta::MdmfstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfsta;
#[doc = "PHASTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phasta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phasta`]
module"]
#[doc(alias = "PHASTA")]
pub type Phasta = crate::Reg<phasta::PhastaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phasta;
#[doc = "LFSR0L (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0l::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0l::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0l`]
module"]
#[doc(alias = "LFSR0L")]
pub type Lfsr0l = crate::Reg<lfsr0l::Lfsr0lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0l;
#[doc = "LFSR0H (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0h::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0h::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0h`]
module"]
#[doc(alias = "LFSR0H")]
pub type Lfsr0h = crate::Reg<lfsr0h::Lfsr0hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0h;
#[doc = "LFSR0BRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0brl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0brl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0brl`]
module"]
#[doc(alias = "LFSR0BRL")]
pub type Lfsr0brl = crate::Reg<lfsr0brl::Lfsr0brlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0brl;
#[doc = "LFSR0BRH (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0brh::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0brh::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0brh`]
module"]
#[doc(alias = "LFSR0BRH")]
pub type Lfsr0brh = crate::Reg<lfsr0brh::Lfsr0brhSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0brh;
#[doc = "LFSR1L (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1l::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1l::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1l`]
module"]
#[doc(alias = "LFSR1L")]
pub type Lfsr1l = crate::Reg<lfsr1l::Lfsr1lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1l;
#[doc = "LFSR1H (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1h::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1h::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1h`]
module"]
#[doc(alias = "LFSR1H")]
pub type Lfsr1h = crate::Reg<lfsr1h::Lfsr1hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1h;
#[doc = "LFSR1BRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1brl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1brl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1brl`]
module"]
#[doc(alias = "LFSR1BRL")]
pub type Lfsr1brl = crate::Reg<lfsr1brl::Lfsr1brlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1brl;
#[doc = "LFSR1BRH (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1brh::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1brh::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1brh`]
module"]
#[doc(alias = "LFSR1BRH")]
pub type Lfsr1brh = crate::Reg<lfsr1brh::Lfsr1brhSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1brh;
#[doc = "LFSR0INL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0inl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0inl`]
module"]
#[doc(alias = "LFSR0INL")]
pub type Lfsr0inl = crate::Reg<lfsr0inl::Lfsr0inlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0inl;
#[doc = "LFSR0N (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0n::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0n::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0n`]
module"]
#[doc(alias = "LFSR0N")]
pub type Lfsr0n = crate::Reg<lfsr0n::Lfsr0nSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0n;
#[doc = "LFSR0INM (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0inm::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0inm`]
module"]
#[doc(alias = "LFSR0INM")]
pub type Lfsr0inm = crate::Reg<lfsr0inm::Lfsr0inmSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0inm;
#[doc = "PHAOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phaout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phaout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phaout0`]
module"]
#[doc(alias = "PHAOUT0")]
pub type Phaout0 = crate::Reg<phaout0::Phaout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phaout0;
#[doc = "LFSR1INL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1inl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1inl`]
module"]
#[doc(alias = "LFSR1INL")]
pub type Lfsr1inl = crate::Reg<lfsr1inl::Lfsr1inlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1inl;
#[doc = "LFSR1N (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1n::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1n::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1n`]
module"]
#[doc(alias = "LFSR1N")]
pub type Lfsr1n = crate::Reg<lfsr1n::Lfsr1nSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1n;
#[doc = "LFSR1INM (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1inm::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1inm`]
module"]
#[doc(alias = "LFSR1INM")]
pub type Lfsr1inm = crate::Reg<lfsr1inm::Lfsr1inmSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1inm;
#[doc = "PHAOUT0BR (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phaout0br::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phaout0br`]
module"]
#[doc(alias = "PHAOUT0BR")]
pub type Phaout0br = crate::Reg<phaout0br::Phaout0brSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phaout0br;
#[doc = "DIVIDENDL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dividendl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dividendl`]
module"]
#[doc(alias = "DIVIDENDL")]
pub type Dividendl = crate::Reg<dividendl::DividendlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dividendl;
#[doc = "DIVIDENDH (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dividendh::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dividendh`]
module"]
#[doc(alias = "DIVIDENDH")]
pub type Dividendh = crate::Reg<dividendh::DividendhSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dividendh;
#[doc = "DIVISORL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divisorl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divisorl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divisorl`]
module"]
#[doc(alias = "DIVISORL")]
pub type Divisorl = crate::Reg<divisorl::DivisorlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divisorl;
#[doc = "DIVISORH (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divisorh::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divisorh::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divisorh`]
module"]
#[doc(alias = "DIVISORH")]
pub type Divisorh = crate::Reg<divisorh::DivisorhSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divisorh;
#[doc = "QUOTIENTL (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`quotientl::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@quotientl`]
module"]
#[doc(alias = "QUOTIENTL")]
pub type Quotientl = crate::Reg<quotientl::QuotientlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod quotientl;
#[doc = "QUOTIENTH (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`quotienth::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@quotienth`]
module"]
#[doc(alias = "QUOTIENTH")]
pub type Quotienth = crate::Reg<quotienth::QuotienthSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod quotienth;
#[doc = "SYSTIM0L (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim0l::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim0l`]
module"]
#[doc(alias = "SYSTIM0L")]
pub type Systim0l = crate::Reg<systim0l::Systim0lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim0l;
#[doc = "SYSTIM0H (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim0h::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim0h`]
module"]
#[doc(alias = "SYSTIM0H")]
pub type Systim0h = crate::Reg<systim0h::Systim0hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim0h;
#[doc = "SYSTIM1L (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim1l::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim1l`]
module"]
#[doc(alias = "SYSTIM1L")]
pub type Systim1l = crate::Reg<systim1l::Systim1lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim1l;
#[doc = "SYSTIM1H (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim1h::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim1h`]
module"]
#[doc(alias = "SYSTIM1H")]
pub type Systim1h = crate::Reg<systim1h::Systim1hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim1h;
#[doc = "SYSTIM2L (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim2l::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim2l`]
module"]
#[doc(alias = "SYSTIM2L")]
pub type Systim2l = crate::Reg<systim2l::Systim2lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim2l;
#[doc = "SYSTIM2H (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim2h::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim2h`]
module"]
#[doc(alias = "SYSTIM2H")]
pub type Systim2h = crate::Reg<systim2h::Systim2hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim2h;
#[doc = "GPI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpi`]
module"]
#[doc(alias = "GPI")]
pub type Gpi = crate::Reg<gpi::GpiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpi;
#[doc = "DIVSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divsta`]
module"]
#[doc(alias = "DIVSTA")]
pub type Divsta = crate::Reg<divsta::DivstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divsta;
#[doc = "FCMD (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcmd::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcmd`]
module"]
#[doc(alias = "FCMD")]
pub type Fcmd = crate::Reg<fcmd::FcmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcmd;
#[doc = "FSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fstat`]
module"]
#[doc(alias = "FSTAT")]
pub type Fstat = crate::Reg<fstat::FstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fstat;
#[doc = "RXFWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfwp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfwp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfwp`]
module"]
#[doc(alias = "RXFWP")]
pub type Rxfwp = crate::Reg<rxfwp::RxfwpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfwp;
#[doc = "RXFRP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfrp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfrp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfrp`]
module"]
#[doc(alias = "RXFRP")]
pub type Rxfrp = crate::Reg<rxfrp::RxfrpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfrp;
#[doc = "RXFSWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfswp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfswp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfswp`]
module"]
#[doc(alias = "RXFSWP")]
pub type Rxfswp = crate::Reg<rxfswp::RxfswpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfswp;
#[doc = "RXFSRP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfsrp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfsrp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfsrp`]
module"]
#[doc(alias = "RXFSRP")]
pub type Rxfsrp = crate::Reg<rxfsrp::RxfsrpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfsrp;
#[doc = "TXFWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfwp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfwp`]
module"]
#[doc(alias = "TXFWP")]
pub type Txfwp = crate::Reg<txfwp::TxfwpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfwp;
#[doc = "TXFRP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfrp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfrp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfrp`]
module"]
#[doc(alias = "TXFRP")]
pub type Txfrp = crate::Reg<txfrp::TxfrpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfrp;
#[doc = "TXFSWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfswp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfswp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfswp`]
module"]
#[doc(alias = "TXFSWP")]
pub type Txfswp = crate::Reg<txfswp::TxfswpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfswp;
#[doc = "TXFSRP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfsrp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfsrp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfsrp`]
module"]
#[doc(alias = "TXFSRP")]
pub type Txfsrp = crate::Reg<txfsrp::TxfsrpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfsrp;
#[doc = "RXFWRITABLE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfwritable::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfwritable`]
module"]
#[doc(alias = "RXFWRITABLE")]
pub type Rxfwritable = crate::Reg<rxfwritable::RxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfwritable;
#[doc = "RXFREADABLE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfreadable::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfreadable`]
module"]
#[doc(alias = "RXFREADABLE")]
pub type Rxfreadable = crate::Reg<rxfreadable::RxfreadableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfreadable;
#[doc = "TXFWRITABLE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwritable::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfwritable`]
module"]
#[doc(alias = "TXFWRITABLE")]
pub type Txfwritable = crate::Reg<txfwritable::TxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfwritable;
#[doc = "TXFREADABLE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfreadable::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfreadable`]
module"]
#[doc(alias = "TXFREADABLE")]
pub type Txfreadable = crate::Reg<txfreadable::TxfreadableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfreadable;
#[doc = "RXFBRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfbrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfbrd`]
module"]
#[doc(alias = "RXFBRD")]
pub type Rxfbrd = crate::Reg<rxfbrd::RxfbrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfbrd;
#[doc = "RXFBWR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfbwr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfbwr`]
module"]
#[doc(alias = "RXFBWR")]
pub type Rxfbwr = crate::Reg<rxfbwr::RxfbwrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfbwr;
#[doc = "TXFBRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfbrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfbrd`]
module"]
#[doc(alias = "TXFBRD")]
pub type Txfbrd = crate::Reg<txfbrd::TxfbrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfbrd;
#[doc = "TXFBWR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfbwr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfbwr`]
module"]
#[doc(alias = "TXFBWR")]
pub type Txfbwr = crate::Reg<txfbwr::TxfbwrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfbwr;
#[doc = "RXFHRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfhrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfhrd`]
module"]
#[doc(alias = "RXFHRD")]
pub type Rxfhrd = crate::Reg<rxfhrd::RxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfhrd;
#[doc = "RXFHWR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfhwr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfhwr`]
module"]
#[doc(alias = "RXFHWR")]
pub type Rxfhwr = crate::Reg<rxfhwr::RxfhwrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfhwr;
#[doc = "TXFHRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfhrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfhrd`]
module"]
#[doc(alias = "TXFHRD")]
pub type Txfhrd = crate::Reg<txfhrd::TxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfhrd;
#[doc = "TXFHWR (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfhwr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfhwr`]
module"]
#[doc(alias = "TXFHWR")]
pub type Txfhwr = crate::Reg<txfhwr::TxfhwrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfhwr;
#[doc = "MCEDATIN1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatin1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcedatin1`]
module"]
#[doc(alias = "MCEDATIN1")]
pub type Mcedatin1 = crate::Reg<mcedatin1::Mcedatin1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcedatin1;
