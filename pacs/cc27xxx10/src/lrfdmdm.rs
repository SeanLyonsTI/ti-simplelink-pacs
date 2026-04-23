#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    enable: Enable,
    fwsrc: Fwsrc,
    init: Init,
    _reserved3: [u8; 0x04],
    demenable0: Demenable0,
    demenable1: Demenable1,
    deminit0: Deminit0,
    deminit1: Deminit1,
    strb0: Strb0,
    strb1: Strb1,
    evt0: Evt0,
    evt1: Evt1,
    evt2: Evt2,
    _reserved12: [u8; 0x04],
    evtmsk0: Evtmsk0,
    evtmsk1: Evtmsk1,
    evtmsk2: Evtmsk2,
    _reserved15: [u8; 0x04],
    evtclr0: Evtclr0,
    evtclr1: Evtclr1,
    evtclr2: Evtclr2,
    _reserved18: [u8; 0x04],
    pdreq: Pdreq,
    api: Api,
    cmdpar0: Cmdpar0,
    cmdpar1: Cmdpar1,
    cmdpar2: Cmdpar2,
    msgbox: Msgbox,
    freq: Freq,
    fifowr: Fifowr,
    fiford: Fiford,
    _reserved27: [u8; 0x04],
    fifowrctrl: Fifowrctrl,
    fifordctrl: Fifordctrl,
    pbedatout1: Pbedatout1,
    fifosta: Fifosta,
    rfedatout0: Rfedatout0,
    rfedatin0: Rfedatin0,
    rfecmdout: Rfecmdout,
    rfecmdin: Rfecmdin,
    pbedatout0: Pbedatout0,
    pbedatin0: Pbedatin0,
    pbecmdout: Pbecmdout,
    pbecmdin: Pbecmdin,
    lqiest: Lqiest,
    pbeevtmux: Pbeevtmux,
    systimevtmux0: Systimevtmux0,
    systimevtmux1: Systimevtmux1,
    adcdigconf: Adcdigconf,
    modprectrl: Modprectrl,
    modsymmap0: Modsymmap0,
    modsymmap1: Modsymmap1,
    modsofttx: Modsofttx,
    baud: Baud,
    baudpre: Baudpre,
    modmain: Modmain,
    demmisc0: Demmisc0,
    demmisc1: Demmisc1,
    demmisc2: Demmisc2,
    demmisc3: Demmisc3,
    demiqmc0: Demiqmc0,
    demdsbu: Demdsbu,
    demdsbu2: Demdsbu2,
    demcodc0: Demcodc0,
    demfidc0: Demfidc0,
    demfexb0: Demfexb0,
    demfife0: Demfife0,
    demmafi0: Demmafi0,
    demmafi1: Demmafi1,
    demmafi2: Demmafi2,
    demc1be0: Demc1be0,
    demc1be1: Demc1be1,
    demc1be2: Demc1be2,
    spare0: Spare0,
    spare1: Spare1,
    spare2: Spare2,
    spare3: Spare3,
    demswqu0: Demswqu0,
    demc1beref0: Demc1beref0,
    demc1beref1: Demc1beref1,
    demc1beref2: Demc1beref2,
    demc1beref3: Demc1beref3,
    modctrl: Modctrl,
    modpreamble: Modpreamble,
    demfrac0: Demfrac0,
    demfrac1: Demfrac1,
    demfrac2: Demfrac2,
    demfrac3: Demfrac3,
    demcodc1: Demcodc1,
    demcodc2: Demcodc2,
    demfidc1: Demfidc1,
    demfidc2: Demfidc2,
    demfife1: Demfife1,
    demmafc0: Demmafc0,
    demmafi4: Demmafi4,
    demswimbal: Demswimbal,
    demsoftpdiff: Demsoftpdiff,
    demdebug: Demdebug,
    vitctrl: Vitctrl,
    vitcompute: Vitcompute,
    vitapmrdback: Vitapmrdback,
    vitstate: Vitstate,
    vitbrmetric10: Vitbrmetric10,
    vitbrmetric32: Vitbrmetric32,
    vitbrmetric54: Vitbrmetric54,
    vitbrmetric76: Vitbrmetric76,
    demdsxb0: Demdsxb0,
    demd2xb0: Demd2xb0,
    _reserved103: [u8; 0x34],
    timctl: Timctl,
    timinc: Timinc,
    timper: Timper,
    timcnt: Timcnt,
    timcapt: Timcapt,
    timebase: Timebase,
    count1in: Count1in,
    count1res: Count1res,
    _reserved111: [u8; 0x04],
    brmacc1: Brmacc1,
    brmacc2: Brmacc2,
    mcetrcctrl: Mcetrcctrl,
    mcetrcstat: Mcetrcstat,
    mcetrccmd: Mcetrccmd,
    mcetrcpar0: Mcetrcpar0,
    mcetrcpar1: Mcetrcpar1,
    rdcapt0: Rdcapt0,
    rdcapt1: Rdcapt1,
    fecapt0: Fecapt0,
    fecapt1: Fecapt1,
    dscapt0: Dscapt0,
    dscapt1: Dscapt1,
    dscapt2: Dscapt2,
    dscapt3: Dscapt3,
    demswqu1: Demswqu1,
    gpoctrl0: Gpoctrl0,
    gpoctrl1: Gpoctrl1,
    rferssi: Rferssi,
    rfemaxrssi: Rfemaxrssi,
    rfedbgain: Rfedbgain,
    sync0: Sync0,
    sync1: Sync1,
    sync2: Sync2,
    sync3: Sync3,
    _reserved136: [u8; 0x08],
    demhdis0: Demhdis0,
    demcohr0: Demcohr0,
    demcohr1: Demcohr1,
    demcohr2: Demcohr2,
    demcohr3: Demcohr3,
    demcohr4: Demcohr4,
    demcohr5: Demcohr5,
    demcohr6: Demcohr6,
    demcohr7: Demcohr7,
    demcohr8: Demcohr8,
    demcohr9: Demcohr9,
    baudcomp: Baudcomp,
    _reserved148: [u8; 0x0c],
    demcmix2: Demcmix2,
    demfb2p0: Demfb2p0,
    demfb2p1: Demfb2p1,
    demfb2p2: Demfb2p2,
    _reserved152: [u8; 0x04],
    demdsbu0: Demdsbu0,
    demdsbu1: Demdsbu1,
    demdsbu3: Demdsbu3,
    demphac0: Demphac0,
    demphac1: Demphac1,
    demphac2: Demphac2,
    demphac3: Demphac3,
    demphac4: Demphac4,
    demphac5: Demphac5,
    demphac6: Demphac6,
    demphac7: Demphac7,
    demphac8: Demphac8,
    demphac9: Demphac9,
    demc1beref4: Demc1beref4,
    demc1beref5: Demc1beref5,
    demc1beref6: Demc1beref6,
    demc1beref7: Demc1beref7,
    demc1be3: Demc1be3,
    demc1be4: Demc1be4,
    demc1be5: Demc1be5,
    demc1be6: Demc1be6,
    demc1be7: Demc1be7,
    demc1be8: Demc1be8,
    demc1be9: Demc1be9,
    demc1be10: Demc1be10,
    demc1be11: Demc1be11,
    demc1be12: Demc1be12,
    demc1be13: Demc1be13,
    demc1be14: Demc1be14,
    demc1be15: Demc1be15,
    _reserved182: [u8; 0x10],
    demc1be20: Demc1be20,
    _reserved183: [u8; 0x04],
    strb2: Strb2,
    evt3: Evt3,
    evtmsk3: Evtmsk3,
    evtclr3: Evtclr3,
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
    #[doc = "0x10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demenable0(&self) -> &Demenable0 {
        &self.demenable0
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demenable1(&self) -> &Demenable1 {
        &self.demenable1
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn deminit0(&self) -> &Deminit0 {
        &self.deminit0
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn deminit1(&self) -> &Deminit1 {
        &self.deminit1
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb0(&self) -> &Strb0 {
        &self.strb0
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb1(&self) -> &Strb1 {
        &self.strb1
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt0(&self) -> &Evt0 {
        &self.evt0
    }
    #[doc = "0x2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt1(&self) -> &Evt1 {
        &self.evt1
    }
    #[doc = "0x30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt2(&self) -> &Evt2 {
        &self.evt2
    }
    #[doc = "0x38 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk0(&self) -> &Evtmsk0 {
        &self.evtmsk0
    }
    #[doc = "0x3c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk1(&self) -> &Evtmsk1 {
        &self.evtmsk1
    }
    #[doc = "0x40 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk2(&self) -> &Evtmsk2 {
        &self.evtmsk2
    }
    #[doc = "0x48 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr0(&self) -> &Evtclr0 {
        &self.evtclr0
    }
    #[doc = "0x4c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr1(&self) -> &Evtclr1 {
        &self.evtclr1
    }
    #[doc = "0x50 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr2(&self) -> &Evtclr2 {
        &self.evtclr2
    }
    #[doc = "0x58 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pdreq(&self) -> &Pdreq {
        &self.pdreq
    }
    #[doc = "0x5c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn api(&self) -> &Api {
        &self.api
    }
    #[doc = "0x60 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar0(&self) -> &Cmdpar0 {
        &self.cmdpar0
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar1(&self) -> &Cmdpar1 {
        &self.cmdpar1
    }
    #[doc = "0x68 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar2(&self) -> &Cmdpar2 {
        &self.cmdpar2
    }
    #[doc = "0x6c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn msgbox(&self) -> &Msgbox {
        &self.msgbox
    }
    #[doc = "0x70 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn freq(&self) -> &Freq {
        &self.freq
    }
    #[doc = "0x74 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifowr(&self) -> &Fifowr {
        &self.fifowr
    }
    #[doc = "0x78 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fiford(&self) -> &Fiford {
        &self.fiford
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifowrctrl(&self) -> &Fifowrctrl {
        &self.fifowrctrl
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifordctrl(&self) -> &Fifordctrl {
        &self.fifordctrl
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatout1(&self) -> &Pbedatout1 {
        &self.pbedatout1
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifosta(&self) -> &Fifosta {
        &self.fifosta
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatout0(&self) -> &Rfedatout0 {
        &self.rfedatout0
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatin0(&self) -> &Rfedatin0 {
        &self.rfedatin0
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdout(&self) -> &Rfecmdout {
        &self.rfecmdout
    }
    #[doc = "0x9c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdin(&self) -> &Rfecmdin {
        &self.rfecmdin
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatout0(&self) -> &Pbedatout0 {
        &self.pbedatout0
    }
    #[doc = "0xa4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatin0(&self) -> &Pbedatin0 {
        &self.pbedatin0
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbecmdout(&self) -> &Pbecmdout {
        &self.pbecmdout
    }
    #[doc = "0xac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbecmdin(&self) -> &Pbecmdin {
        &self.pbecmdin
    }
    #[doc = "0xb0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lqiest(&self) -> &Lqiest {
        &self.lqiest
    }
    #[doc = "0xb4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbeevtmux(&self) -> &Pbeevtmux {
        &self.pbeevtmux
    }
    #[doc = "0xb8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systimevtmux0(&self) -> &Systimevtmux0 {
        &self.systimevtmux0
    }
    #[doc = "0xbc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systimevtmux1(&self) -> &Systimevtmux1 {
        &self.systimevtmux1
    }
    #[doc = "0xc0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn adcdigconf(&self) -> &Adcdigconf {
        &self.adcdigconf
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modprectrl(&self) -> &Modprectrl {
        &self.modprectrl
    }
    #[doc = "0xc8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modsymmap0(&self) -> &Modsymmap0 {
        &self.modsymmap0
    }
    #[doc = "0xcc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modsymmap1(&self) -> &Modsymmap1 {
        &self.modsymmap1
    }
    #[doc = "0xd0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modsofttx(&self) -> &Modsofttx {
        &self.modsofttx
    }
    #[doc = "0xd4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn baud(&self) -> &Baud {
        &self.baud
    }
    #[doc = "0xd8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn baudpre(&self) -> &Baudpre {
        &self.baudpre
    }
    #[doc = "0xdc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modmain(&self) -> &Modmain {
        &self.modmain
    }
    #[doc = "0xe0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmisc0(&self) -> &Demmisc0 {
        &self.demmisc0
    }
    #[doc = "0xe4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmisc1(&self) -> &Demmisc1 {
        &self.demmisc1
    }
    #[doc = "0xe8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmisc2(&self) -> &Demmisc2 {
        &self.demmisc2
    }
    #[doc = "0xec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmisc3(&self) -> &Demmisc3 {
        &self.demmisc3
    }
    #[doc = "0xf0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demiqmc0(&self) -> &Demiqmc0 {
        &self.demiqmc0
    }
    #[doc = "0xf4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu(&self) -> &Demdsbu {
        &self.demdsbu
    }
    #[doc = "0xf8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu2(&self) -> &Demdsbu2 {
        &self.demdsbu2
    }
    #[doc = "0xfc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcodc0(&self) -> &Demcodc0 {
        &self.demcodc0
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfidc0(&self) -> &Demfidc0 {
        &self.demfidc0
    }
    #[doc = "0x104 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfexb0(&self) -> &Demfexb0 {
        &self.demfexb0
    }
    #[doc = "0x108 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfife0(&self) -> &Demfife0 {
        &self.demfife0
    }
    #[doc = "0x10c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafi0(&self) -> &Demmafi0 {
        &self.demmafi0
    }
    #[doc = "0x110 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafi1(&self) -> &Demmafi1 {
        &self.demmafi1
    }
    #[doc = "0x114 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafi2(&self) -> &Demmafi2 {
        &self.demmafi2
    }
    #[doc = "0x118 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be0(&self) -> &Demc1be0 {
        &self.demc1be0
    }
    #[doc = "0x11c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be1(&self) -> &Demc1be1 {
        &self.demc1be1
    }
    #[doc = "0x120 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be2(&self) -> &Demc1be2 {
        &self.demc1be2
    }
    #[doc = "0x124 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare0(&self) -> &Spare0 {
        &self.spare0
    }
    #[doc = "0x128 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare1(&self) -> &Spare1 {
        &self.spare1
    }
    #[doc = "0x12c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare2(&self) -> &Spare2 {
        &self.spare2
    }
    #[doc = "0x130 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare3(&self) -> &Spare3 {
        &self.spare3
    }
    #[doc = "0x134 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demswqu0(&self) -> &Demswqu0 {
        &self.demswqu0
    }
    #[doc = "0x138 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref0(&self) -> &Demc1beref0 {
        &self.demc1beref0
    }
    #[doc = "0x13c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref1(&self) -> &Demc1beref1 {
        &self.demc1beref1
    }
    #[doc = "0x140 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref2(&self) -> &Demc1beref2 {
        &self.demc1beref2
    }
    #[doc = "0x144 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref3(&self) -> &Demc1beref3 {
        &self.demc1beref3
    }
    #[doc = "0x148 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modctrl(&self) -> &Modctrl {
        &self.modctrl
    }
    #[doc = "0x14c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modpreamble(&self) -> &Modpreamble {
        &self.modpreamble
    }
    #[doc = "0x150 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfrac0(&self) -> &Demfrac0 {
        &self.demfrac0
    }
    #[doc = "0x154 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfrac1(&self) -> &Demfrac1 {
        &self.demfrac1
    }
    #[doc = "0x158 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfrac2(&self) -> &Demfrac2 {
        &self.demfrac2
    }
    #[doc = "0x15c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfrac3(&self) -> &Demfrac3 {
        &self.demfrac3
    }
    #[doc = "0x160 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcodc1(&self) -> &Demcodc1 {
        &self.demcodc1
    }
    #[doc = "0x164 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcodc2(&self) -> &Demcodc2 {
        &self.demcodc2
    }
    #[doc = "0x168 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfidc1(&self) -> &Demfidc1 {
        &self.demfidc1
    }
    #[doc = "0x16c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfidc2(&self) -> &Demfidc2 {
        &self.demfidc2
    }
    #[doc = "0x170 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfife1(&self) -> &Demfife1 {
        &self.demfife1
    }
    #[doc = "0x174 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafc0(&self) -> &Demmafc0 {
        &self.demmafc0
    }
    #[doc = "0x178 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafi4(&self) -> &Demmafi4 {
        &self.demmafi4
    }
    #[doc = "0x17c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demswimbal(&self) -> &Demswimbal {
        &self.demswimbal
    }
    #[doc = "0x180 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demsoftpdiff(&self) -> &Demsoftpdiff {
        &self.demsoftpdiff
    }
    #[doc = "0x184 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdebug(&self) -> &Demdebug {
        &self.demdebug
    }
    #[doc = "0x188 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitctrl(&self) -> &Vitctrl {
        &self.vitctrl
    }
    #[doc = "0x18c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitcompute(&self) -> &Vitcompute {
        &self.vitcompute
    }
    #[doc = "0x190 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitapmrdback(&self) -> &Vitapmrdback {
        &self.vitapmrdback
    }
    #[doc = "0x194 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitstate(&self) -> &Vitstate {
        &self.vitstate
    }
    #[doc = "0x198 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitbrmetric10(&self) -> &Vitbrmetric10 {
        &self.vitbrmetric10
    }
    #[doc = "0x19c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitbrmetric32(&self) -> &Vitbrmetric32 {
        &self.vitbrmetric32
    }
    #[doc = "0x1a0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitbrmetric54(&self) -> &Vitbrmetric54 {
        &self.vitbrmetric54
    }
    #[doc = "0x1a4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitbrmetric76(&self) -> &Vitbrmetric76 {
        &self.vitbrmetric76
    }
    #[doc = "0x1a8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsxb0(&self) -> &Demdsxb0 {
        &self.demdsxb0
    }
    #[doc = "0x1ac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demd2xb0(&self) -> &Demd2xb0 {
        &self.demd2xb0
    }
    #[doc = "0x1e4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl(&self) -> &Timctl {
        &self.timctl
    }
    #[doc = "0x1e8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timinc(&self) -> &Timinc {
        &self.timinc
    }
    #[doc = "0x1ec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper(&self) -> &Timper {
        &self.timper
    }
    #[doc = "0x1f0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcnt(&self) -> &Timcnt {
        &self.timcnt
    }
    #[doc = "0x1f4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt(&self) -> &Timcapt {
        &self.timcapt
    }
    #[doc = "0x1f8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timebase(&self) -> &Timebase {
        &self.timebase
    }
    #[doc = "0x1fc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn count1in(&self) -> &Count1in {
        &self.count1in
    }
    #[doc = "0x200 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn count1res(&self) -> &Count1res {
        &self.count1res
    }
    #[doc = "0x208 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn brmacc1(&self) -> &Brmacc1 {
        &self.brmacc1
    }
    #[doc = "0x20c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn brmacc2(&self) -> &Brmacc2 {
        &self.brmacc2
    }
    #[doc = "0x210 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrcctrl(&self) -> &Mcetrcctrl {
        &self.mcetrcctrl
    }
    #[doc = "0x214 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrcstat(&self) -> &Mcetrcstat {
        &self.mcetrcstat
    }
    #[doc = "0x218 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrccmd(&self) -> &Mcetrccmd {
        &self.mcetrccmd
    }
    #[doc = "0x21c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrcpar0(&self) -> &Mcetrcpar0 {
        &self.mcetrcpar0
    }
    #[doc = "0x220 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrcpar1(&self) -> &Mcetrcpar1 {
        &self.mcetrcpar1
    }
    #[doc = "0x224 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rdcapt0(&self) -> &Rdcapt0 {
        &self.rdcapt0
    }
    #[doc = "0x228 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rdcapt1(&self) -> &Rdcapt1 {
        &self.rdcapt1
    }
    #[doc = "0x22c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fecapt0(&self) -> &Fecapt0 {
        &self.fecapt0
    }
    #[doc = "0x230 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fecapt1(&self) -> &Fecapt1 {
        &self.fecapt1
    }
    #[doc = "0x234 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dscapt0(&self) -> &Dscapt0 {
        &self.dscapt0
    }
    #[doc = "0x238 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dscapt1(&self) -> &Dscapt1 {
        &self.dscapt1
    }
    #[doc = "0x23c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dscapt2(&self) -> &Dscapt2 {
        &self.dscapt2
    }
    #[doc = "0x240 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dscapt3(&self) -> &Dscapt3 {
        &self.dscapt3
    }
    #[doc = "0x244 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demswqu1(&self) -> &Demswqu1 {
        &self.demswqu1
    }
    #[doc = "0x248 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctrl0(&self) -> &Gpoctrl0 {
        &self.gpoctrl0
    }
    #[doc = "0x24c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctrl1(&self) -> &Gpoctrl1 {
        &self.gpoctrl1
    }
    #[doc = "0x250 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rferssi(&self) -> &Rferssi {
        &self.rferssi
    }
    #[doc = "0x254 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfemaxrssi(&self) -> &Rfemaxrssi {
        &self.rfemaxrssi
    }
    #[doc = "0x258 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedbgain(&self) -> &Rfedbgain {
        &self.rfedbgain
    }
    #[doc = "0x25c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync0(&self) -> &Sync0 {
        &self.sync0
    }
    #[doc = "0x260 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync1(&self) -> &Sync1 {
        &self.sync1
    }
    #[doc = "0x264 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync2(&self) -> &Sync2 {
        &self.sync2
    }
    #[doc = "0x268 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync3(&self) -> &Sync3 {
        &self.sync3
    }
    #[doc = "0x274 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demhdis0(&self) -> &Demhdis0 {
        &self.demhdis0
    }
    #[doc = "0x278 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr0(&self) -> &Demcohr0 {
        &self.demcohr0
    }
    #[doc = "0x27c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr1(&self) -> &Demcohr1 {
        &self.demcohr1
    }
    #[doc = "0x280 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr2(&self) -> &Demcohr2 {
        &self.demcohr2
    }
    #[doc = "0x284 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr3(&self) -> &Demcohr3 {
        &self.demcohr3
    }
    #[doc = "0x288 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr4(&self) -> &Demcohr4 {
        &self.demcohr4
    }
    #[doc = "0x28c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr5(&self) -> &Demcohr5 {
        &self.demcohr5
    }
    #[doc = "0x290 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr6(&self) -> &Demcohr6 {
        &self.demcohr6
    }
    #[doc = "0x294 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr7(&self) -> &Demcohr7 {
        &self.demcohr7
    }
    #[doc = "0x298 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr8(&self) -> &Demcohr8 {
        &self.demcohr8
    }
    #[doc = "0x29c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr9(&self) -> &Demcohr9 {
        &self.demcohr9
    }
    #[doc = "0x2a0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn baudcomp(&self) -> &Baudcomp {
        &self.baudcomp
    }
    #[doc = "0x2b0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcmix2(&self) -> &Demcmix2 {
        &self.demcmix2
    }
    #[doc = "0x2b4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfb2p0(&self) -> &Demfb2p0 {
        &self.demfb2p0
    }
    #[doc = "0x2b8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfb2p1(&self) -> &Demfb2p1 {
        &self.demfb2p1
    }
    #[doc = "0x2bc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfb2p2(&self) -> &Demfb2p2 {
        &self.demfb2p2
    }
    #[doc = "0x2c4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu0(&self) -> &Demdsbu0 {
        &self.demdsbu0
    }
    #[doc = "0x2c8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu1(&self) -> &Demdsbu1 {
        &self.demdsbu1
    }
    #[doc = "0x2cc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu3(&self) -> &Demdsbu3 {
        &self.demdsbu3
    }
    #[doc = "0x2d0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac0(&self) -> &Demphac0 {
        &self.demphac0
    }
    #[doc = "0x2d4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac1(&self) -> &Demphac1 {
        &self.demphac1
    }
    #[doc = "0x2d8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac2(&self) -> &Demphac2 {
        &self.demphac2
    }
    #[doc = "0x2dc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac3(&self) -> &Demphac3 {
        &self.demphac3
    }
    #[doc = "0x2e0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac4(&self) -> &Demphac4 {
        &self.demphac4
    }
    #[doc = "0x2e4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac5(&self) -> &Demphac5 {
        &self.demphac5
    }
    #[doc = "0x2e8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac6(&self) -> &Demphac6 {
        &self.demphac6
    }
    #[doc = "0x2ec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac7(&self) -> &Demphac7 {
        &self.demphac7
    }
    #[doc = "0x2f0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac8(&self) -> &Demphac8 {
        &self.demphac8
    }
    #[doc = "0x2f4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac9(&self) -> &Demphac9 {
        &self.demphac9
    }
    #[doc = "0x2f8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref4(&self) -> &Demc1beref4 {
        &self.demc1beref4
    }
    #[doc = "0x2fc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref5(&self) -> &Demc1beref5 {
        &self.demc1beref5
    }
    #[doc = "0x300 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref6(&self) -> &Demc1beref6 {
        &self.demc1beref6
    }
    #[doc = "0x304 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref7(&self) -> &Demc1beref7 {
        &self.demc1beref7
    }
    #[doc = "0x308 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be3(&self) -> &Demc1be3 {
        &self.demc1be3
    }
    #[doc = "0x30c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be4(&self) -> &Demc1be4 {
        &self.demc1be4
    }
    #[doc = "0x310 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be5(&self) -> &Demc1be5 {
        &self.demc1be5
    }
    #[doc = "0x314 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be6(&self) -> &Demc1be6 {
        &self.demc1be6
    }
    #[doc = "0x318 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be7(&self) -> &Demc1be7 {
        &self.demc1be7
    }
    #[doc = "0x31c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be8(&self) -> &Demc1be8 {
        &self.demc1be8
    }
    #[doc = "0x320 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be9(&self) -> &Demc1be9 {
        &self.demc1be9
    }
    #[doc = "0x324 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be10(&self) -> &Demc1be10 {
        &self.demc1be10
    }
    #[doc = "0x328 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be11(&self) -> &Demc1be11 {
        &self.demc1be11
    }
    #[doc = "0x32c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be12(&self) -> &Demc1be12 {
        &self.demc1be12
    }
    #[doc = "0x330 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be13(&self) -> &Demc1be13 {
        &self.demc1be13
    }
    #[doc = "0x334 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be14(&self) -> &Demc1be14 {
        &self.demc1be14
    }
    #[doc = "0x338 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be15(&self) -> &Demc1be15 {
        &self.demc1be15
    }
    #[doc = "0x34c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be20(&self) -> &Demc1be20 {
        &self.demc1be20
    }
    #[doc = "0x354 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb2(&self) -> &Strb2 {
        &self.strb2
    }
    #[doc = "0x358 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt3(&self) -> &Evt3 {
        &self.evt3
    }
    #[doc = "0x35c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk3(&self) -> &Evtmsk3 {
        &self.evtmsk3
    }
    #[doc = "0x360 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr3(&self) -> &Evtclr3 {
        &self.evtclr3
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
#[doc = "DEMENABLE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demenable0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demenable0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demenable0`]
module"]
#[doc(alias = "DEMENABLE0")]
pub type Demenable0 = crate::Reg<demenable0::Demenable0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demenable0;
#[doc = "DEMENABLE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demenable1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demenable1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demenable1`]
module"]
#[doc(alias = "DEMENABLE1")]
pub type Demenable1 = crate::Reg<demenable1::Demenable1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demenable1;
#[doc = "DEMINIT0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`deminit0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@deminit0`]
module"]
#[doc(alias = "DEMINIT0")]
pub type Deminit0 = crate::Reg<deminit0::Deminit0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod deminit0;
#[doc = "DEMINIT1 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`deminit1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@deminit1`]
module"]
#[doc(alias = "DEMINIT1")]
pub type Deminit1 = crate::Reg<deminit1::Deminit1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod deminit1;
#[doc = "STRB0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strb0`]
module"]
#[doc(alias = "STRB0")]
pub type Strb0 = crate::Reg<strb0::Strb0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strb0;
#[doc = "STRB1 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strb1`]
module"]
#[doc(alias = "STRB1")]
pub type Strb1 = crate::Reg<strb1::Strb1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strb1;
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
#[doc = "EVT2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt2`]
module"]
#[doc(alias = "EVT2")]
pub type Evt2 = crate::Reg<evt2::Evt2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt2;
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
#[doc = "EVTMSK2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk2`]
module"]
#[doc(alias = "EVTMSK2")]
pub type Evtmsk2 = crate::Reg<evtmsk2::Evtmsk2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk2;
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
#[doc = "EVTCLR2 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr2::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr2`]
module"]
#[doc(alias = "EVTCLR2")]
pub type Evtclr2 = crate::Reg<evtclr2::Evtclr2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr2;
#[doc = "PDREQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pdreq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdreq`]
module"]
#[doc(alias = "PDREQ")]
pub type Pdreq = crate::Reg<pdreq::PdreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pdreq;
#[doc = "API (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`api::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@api`]
module"]
#[doc(alias = "API")]
pub type Api = crate::Reg<api::ApiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod api;
#[doc = "CMDPAR0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar0`]
module"]
#[doc(alias = "CMDPAR0")]
pub type Cmdpar0 = crate::Reg<cmdpar0::Cmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar0;
#[doc = "CMDPAR1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar1`]
module"]
#[doc(alias = "CMDPAR1")]
pub type Cmdpar1 = crate::Reg<cmdpar1::Cmdpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar1;
#[doc = "CMDPAR2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar2`]
module"]
#[doc(alias = "CMDPAR2")]
pub type Cmdpar2 = crate::Reg<cmdpar2::Cmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar2;
#[doc = "MSGBOX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`msgbox::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@msgbox`]
module"]
#[doc(alias = "MSGBOX")]
pub type Msgbox = crate::Reg<msgbox::MsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod msgbox;
#[doc = "FREQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`freq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`freq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq`]
module"]
#[doc(alias = "FREQ")]
pub type Freq = crate::Reg<freq::FreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod freq;
#[doc = "FIFOWR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifowr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifowr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifowr`]
module"]
#[doc(alias = "FIFOWR")]
pub type Fifowr = crate::Reg<fifowr::FifowrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifowr;
#[doc = "FIFORD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fiford::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fiford`]
module"]
#[doc(alias = "FIFORD")]
pub type Fiford = crate::Reg<fiford::FifordSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fiford;
#[doc = "FIFOWRCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifowrctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifowrctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifowrctrl`]
module"]
#[doc(alias = "FIFOWRCTRL")]
pub type Fifowrctrl = crate::Reg<fifowrctrl::FifowrctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifowrctrl;
#[doc = "FIFORDCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifordctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifordctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifordctrl`]
module"]
#[doc(alias = "FIFORDCTRL")]
pub type Fifordctrl = crate::Reg<fifordctrl::FifordctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifordctrl;
#[doc = "PBEDATOUT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatout1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatout1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbedatout1`]
module"]
#[doc(alias = "PBEDATOUT1")]
pub type Pbedatout1 = crate::Reg<pbedatout1::Pbedatout1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbedatout1;
#[doc = "FIFOSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifosta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifosta`]
module"]
#[doc(alias = "FIFOSTA")]
pub type Fifosta = crate::Reg<fifosta::FifostaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifosta;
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
#[doc = "PBEDATOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbedatout0`]
module"]
#[doc(alias = "PBEDATOUT0")]
pub type Pbedatout0 = crate::Reg<pbedatout0::Pbedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbedatout0;
#[doc = "PBEDATIN0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatin0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbedatin0`]
module"]
#[doc(alias = "PBEDATIN0")]
pub type Pbedatin0 = crate::Reg<pbedatin0::Pbedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbedatin0;
#[doc = "PBECMDOUT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbecmdout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbecmdout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbecmdout`]
module"]
#[doc(alias = "PBECMDOUT")]
pub type Pbecmdout = crate::Reg<pbecmdout::PbecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbecmdout;
#[doc = "PBECMDIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbecmdin::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbecmdin`]
module"]
#[doc(alias = "PBECMDIN")]
pub type Pbecmdin = crate::Reg<pbecmdin::PbecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbecmdin;
#[doc = "LQIEST (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lqiest::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lqiest::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lqiest`]
module"]
#[doc(alias = "LQIEST")]
pub type Lqiest = crate::Reg<lqiest::LqiestSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lqiest;
#[doc = "PBEEVTMUX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbeevtmux::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbeevtmux::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbeevtmux`]
module"]
#[doc(alias = "PBEEVTMUX")]
pub type Pbeevtmux = crate::Reg<pbeevtmux::PbeevtmuxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbeevtmux;
#[doc = "SYSTIMEVTMUX0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimevtmux0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`systimevtmux0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systimevtmux0`]
module"]
#[doc(alias = "SYSTIMEVTMUX0")]
pub type Systimevtmux0 = crate::Reg<systimevtmux0::Systimevtmux0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systimevtmux0;
#[doc = "SYSTIMEVTMUX1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimevtmux1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`systimevtmux1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systimevtmux1`]
module"]
#[doc(alias = "SYSTIMEVTMUX1")]
pub type Systimevtmux1 = crate::Reg<systimevtmux1::Systimevtmux1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systimevtmux1;
#[doc = "ADCDIGCONF (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`adcdigconf::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`adcdigconf::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adcdigconf`]
module"]
#[doc(alias = "ADCDIGCONF")]
pub type Adcdigconf = crate::Reg<adcdigconf::AdcdigconfSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod adcdigconf;
#[doc = "MODPRECTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modprectrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modprectrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modprectrl`]
module"]
#[doc(alias = "MODPRECTRL")]
pub type Modprectrl = crate::Reg<modprectrl::ModprectrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modprectrl;
#[doc = "MODSYMMAP0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsymmap0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsymmap0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modsymmap0`]
module"]
#[doc(alias = "MODSYMMAP0")]
pub type Modsymmap0 = crate::Reg<modsymmap0::Modsymmap0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modsymmap0;
#[doc = "MODSYMMAP1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsymmap1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsymmap1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modsymmap1`]
module"]
#[doc(alias = "MODSYMMAP1")]
pub type Modsymmap1 = crate::Reg<modsymmap1::Modsymmap1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modsymmap1;
#[doc = "MODSOFTTX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsofttx::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsofttx::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modsofttx`]
module"]
#[doc(alias = "MODSOFTTX")]
pub type Modsofttx = crate::Reg<modsofttx::ModsofttxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modsofttx;
#[doc = "BAUD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baud::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baud::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@baud`]
module"]
#[doc(alias = "BAUD")]
pub type Baud = crate::Reg<baud::BaudSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod baud;
#[doc = "BAUDPRE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baudpre::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baudpre::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@baudpre`]
module"]
#[doc(alias = "BAUDPRE")]
pub type Baudpre = crate::Reg<baudpre::BaudpreSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod baudpre;
#[doc = "MODMAIN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modmain::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modmain::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modmain`]
module"]
#[doc(alias = "MODMAIN")]
pub type Modmain = crate::Reg<modmain::ModmainSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modmain;
#[doc = "DEMMISC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmisc0`]
module"]
#[doc(alias = "DEMMISC0")]
pub type Demmisc0 = crate::Reg<demmisc0::Demmisc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmisc0;
#[doc = "DEMMISC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmisc1`]
module"]
#[doc(alias = "DEMMISC1")]
pub type Demmisc1 = crate::Reg<demmisc1::Demmisc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmisc1;
#[doc = "DEMMISC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmisc2`]
module"]
#[doc(alias = "DEMMISC2")]
pub type Demmisc2 = crate::Reg<demmisc2::Demmisc2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmisc2;
#[doc = "DEMMISC3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmisc3`]
module"]
#[doc(alias = "DEMMISC3")]
pub type Demmisc3 = crate::Reg<demmisc3::Demmisc3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmisc3;
#[doc = "DEMIQMC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demiqmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demiqmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demiqmc0`]
module"]
#[doc(alias = "DEMIQMC0")]
pub type Demiqmc0 = crate::Reg<demiqmc0::Demiqmc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demiqmc0;
#[doc = "DEMDSBU (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu`]
module"]
#[doc(alias = "DEMDSBU")]
pub type Demdsbu = crate::Reg<demdsbu::DemdsbuSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu;
#[doc = "DEMCODC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcodc0`]
module"]
#[doc(alias = "DEMCODC0")]
pub type Demcodc0 = crate::Reg<demcodc0::Demcodc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcodc0;
#[doc = "DEMFIDC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfidc0`]
module"]
#[doc(alias = "DEMFIDC0")]
pub type Demfidc0 = crate::Reg<demfidc0::Demfidc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfidc0;
#[doc = "DEMFEXB0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfexb0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfexb0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfexb0`]
module"]
#[doc(alias = "DEMFEXB0")]
pub type Demfexb0 = crate::Reg<demfexb0::Demfexb0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfexb0;
#[doc = "DEMFIFE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfife0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfife0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfife0`]
module"]
#[doc(alias = "DEMFIFE0")]
pub type Demfife0 = crate::Reg<demfife0::Demfife0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfife0;
#[doc = "DEMMAFI0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafi0`]
module"]
#[doc(alias = "DEMMAFI0")]
pub type Demmafi0 = crate::Reg<demmafi0::Demmafi0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafi0;
#[doc = "DEMMAFI1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafi1`]
module"]
#[doc(alias = "DEMMAFI1")]
pub type Demmafi1 = crate::Reg<demmafi1::Demmafi1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafi1;
#[doc = "DEMMAFI2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafi2`]
module"]
#[doc(alias = "DEMMAFI2")]
pub type Demmafi2 = crate::Reg<demmafi2::Demmafi2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafi2;
#[doc = "DEMC1BE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be0`]
module"]
#[doc(alias = "DEMC1BE0")]
pub type Demc1be0 = crate::Reg<demc1be0::Demc1be0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be0;
#[doc = "DEMC1BE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be1`]
module"]
#[doc(alias = "DEMC1BE1")]
pub type Demc1be1 = crate::Reg<demc1be1::Demc1be1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be1;
#[doc = "DEMC1BE2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be2`]
module"]
#[doc(alias = "DEMC1BE2")]
pub type Demc1be2 = crate::Reg<demc1be2::Demc1be2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be2;
#[doc = "SPARE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare0`]
module"]
#[doc(alias = "SPARE0")]
pub type Spare0 = crate::Reg<spare0::Spare0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare0;
#[doc = "SPARE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare1`]
module"]
#[doc(alias = "SPARE1")]
pub type Spare1 = crate::Reg<spare1::Spare1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare1;
#[doc = "SPARE2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare2`]
module"]
#[doc(alias = "SPARE2")]
pub type Spare2 = crate::Reg<spare2::Spare2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare2;
#[doc = "SPARE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare3`]
module"]
#[doc(alias = "SPARE3")]
pub type Spare3 = crate::Reg<spare3::Spare3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare3;
#[doc = "DEMSWQU0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswqu0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswqu0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demswqu0`]
module"]
#[doc(alias = "DEMSWQU0")]
pub type Demswqu0 = crate::Reg<demswqu0::Demswqu0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demswqu0;
#[doc = "DEMC1BEREF0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref0`]
module"]
#[doc(alias = "DEMC1BEREF0")]
pub type Demc1beref0 = crate::Reg<demc1beref0::Demc1beref0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref0;
#[doc = "DEMC1BEREF1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref1`]
module"]
#[doc(alias = "DEMC1BEREF1")]
pub type Demc1beref1 = crate::Reg<demc1beref1::Demc1beref1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref1;
#[doc = "DEMC1BEREF2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref2`]
module"]
#[doc(alias = "DEMC1BEREF2")]
pub type Demc1beref2 = crate::Reg<demc1beref2::Demc1beref2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref2;
#[doc = "DEMC1BEREF3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref3`]
module"]
#[doc(alias = "DEMC1BEREF3")]
pub type Demc1beref3 = crate::Reg<demc1beref3::Demc1beref3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref3;
#[doc = "MODCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modctrl`]
module"]
#[doc(alias = "MODCTRL")]
pub type Modctrl = crate::Reg<modctrl::ModctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modctrl;
#[doc = "MODPREAMBLE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modpreamble::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modpreamble::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modpreamble`]
module"]
#[doc(alias = "MODPREAMBLE")]
pub type Modpreamble = crate::Reg<modpreamble::ModpreambleSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modpreamble;
#[doc = "DEMFRAC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfrac0`]
module"]
#[doc(alias = "DEMFRAC0")]
pub type Demfrac0 = crate::Reg<demfrac0::Demfrac0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfrac0;
#[doc = "DEMFRAC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfrac1`]
module"]
#[doc(alias = "DEMFRAC1")]
pub type Demfrac1 = crate::Reg<demfrac1::Demfrac1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfrac1;
#[doc = "DEMFRAC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfrac2`]
module"]
#[doc(alias = "DEMFRAC2")]
pub type Demfrac2 = crate::Reg<demfrac2::Demfrac2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfrac2;
#[doc = "DEMFRAC3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfrac3`]
module"]
#[doc(alias = "DEMFRAC3")]
pub type Demfrac3 = crate::Reg<demfrac3::Demfrac3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfrac3;
#[doc = "DEMCODC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcodc1`]
module"]
#[doc(alias = "DEMCODC1")]
pub type Demcodc1 = crate::Reg<demcodc1::Demcodc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcodc1;
#[doc = "DEMCODC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcodc2`]
module"]
#[doc(alias = "DEMCODC2")]
pub type Demcodc2 = crate::Reg<demcodc2::Demcodc2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcodc2;
#[doc = "DEMFIDC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfidc1`]
module"]
#[doc(alias = "DEMFIDC1")]
pub type Demfidc1 = crate::Reg<demfidc1::Demfidc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfidc1;
#[doc = "DEMFIDC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfidc2`]
module"]
#[doc(alias = "DEMFIDC2")]
pub type Demfidc2 = crate::Reg<demfidc2::Demfidc2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfidc2;
#[doc = "DEMFIFE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfife1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfife1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfife1`]
module"]
#[doc(alias = "DEMFIFE1")]
pub type Demfife1 = crate::Reg<demfife1::Demfife1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfife1;
#[doc = "DEMMAFC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafc0`]
module"]
#[doc(alias = "DEMMAFC0")]
pub type Demmafc0 = crate::Reg<demmafc0::Demmafc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafc0;
#[doc = "DEMMAFI4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafi4`]
module"]
#[doc(alias = "DEMMAFI4")]
pub type Demmafi4 = crate::Reg<demmafi4::Demmafi4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafi4;
#[doc = "DEMSWIMBAL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswimbal::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswimbal::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demswimbal`]
module"]
#[doc(alias = "DEMSWIMBAL")]
pub type Demswimbal = crate::Reg<demswimbal::DemswimbalSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demswimbal;
#[doc = "DEMSOFTPDIFF (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demsoftpdiff::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demsoftpdiff::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demsoftpdiff`]
module"]
#[doc(alias = "DEMSOFTPDIFF")]
pub type Demsoftpdiff = crate::Reg<demsoftpdiff::DemsoftpdiffSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demsoftpdiff;
#[doc = "DEMDEBUG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdebug::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdebug::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdebug`]
module"]
#[doc(alias = "DEMDEBUG")]
pub type Demdebug = crate::Reg<demdebug::DemdebugSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdebug;
#[doc = "VITCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitctrl`]
module"]
#[doc(alias = "VITCTRL")]
pub type Vitctrl = crate::Reg<vitctrl::VitctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitctrl;
#[doc = "VITCOMPUTE (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitcompute::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitcompute`]
module"]
#[doc(alias = "VITCOMPUTE")]
pub type Vitcompute = crate::Reg<vitcompute::VitcomputeSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitcompute;
#[doc = "VITAPMRDBACK (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitapmrdback::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitapmrdback`]
module"]
#[doc(alias = "VITAPMRDBACK")]
pub type Vitapmrdback = crate::Reg<vitapmrdback::VitapmrdbackSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitapmrdback;
#[doc = "VITSTATE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitstate::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitstate`]
module"]
#[doc(alias = "VITSTATE")]
pub type Vitstate = crate::Reg<vitstate::VitstateSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitstate;
#[doc = "VITBRMETRIC10 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric10::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric10::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitbrmetric10`]
module"]
#[doc(alias = "VITBRMETRIC10")]
pub type Vitbrmetric10 = crate::Reg<vitbrmetric10::Vitbrmetric10Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitbrmetric10;
#[doc = "VITBRMETRIC32 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric32::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric32::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitbrmetric32`]
module"]
#[doc(alias = "VITBRMETRIC32")]
pub type Vitbrmetric32 = crate::Reg<vitbrmetric32::Vitbrmetric32Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitbrmetric32;
#[doc = "VITBRMETRIC54 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric54::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric54::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitbrmetric54`]
module"]
#[doc(alias = "VITBRMETRIC54")]
pub type Vitbrmetric54 = crate::Reg<vitbrmetric54::Vitbrmetric54Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitbrmetric54;
#[doc = "VITBRMETRIC76 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric76::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric76::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitbrmetric76`]
module"]
#[doc(alias = "VITBRMETRIC76")]
pub type Vitbrmetric76 = crate::Reg<vitbrmetric76::Vitbrmetric76Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitbrmetric76;
#[doc = "DEMDSXB0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsxb0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsxb0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsxb0`]
module"]
#[doc(alias = "DEMDSXB0")]
pub type Demdsxb0 = crate::Reg<demdsxb0::Demdsxb0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsxb0;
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
#[doc = "TIMEBASE (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timebase::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timebase`]
module"]
#[doc(alias = "TIMEBASE")]
pub type Timebase = crate::Reg<timebase::TimebaseSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timebase;
#[doc = "COUNT1IN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`count1in::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`count1in::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@count1in`]
module"]
#[doc(alias = "COUNT1IN")]
pub type Count1in = crate::Reg<count1in::Count1inSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod count1in;
#[doc = "COUNT1RES (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`count1res::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@count1res`]
module"]
#[doc(alias = "COUNT1RES")]
pub type Count1res = crate::Reg<count1res::Count1resSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod count1res;
#[doc = "BRMACC1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`brmacc1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@brmacc1`]
module"]
#[doc(alias = "BRMACC1")]
pub type Brmacc1 = crate::Reg<brmacc1::Brmacc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod brmacc1;
#[doc = "BRMACC2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`brmacc2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@brmacc2`]
module"]
#[doc(alias = "BRMACC2")]
pub type Brmacc2 = crate::Reg<brmacc2::Brmacc2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod brmacc2;
#[doc = "MCETRCCTRL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrcctrl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrcctrl`]
module"]
#[doc(alias = "MCETRCCTRL")]
pub type Mcetrcctrl = crate::Reg<mcetrcctrl::McetrcctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrcctrl;
#[doc = "MCETRCSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrcstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrcstat`]
module"]
#[doc(alias = "MCETRCSTAT")]
pub type Mcetrcstat = crate::Reg<mcetrcstat::McetrcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrcstat;
#[doc = "MCETRCCMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrccmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrccmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrccmd`]
module"]
#[doc(alias = "MCETRCCMD")]
pub type Mcetrccmd = crate::Reg<mcetrccmd::McetrccmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrccmd;
#[doc = "MCETRCPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrcpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrcpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrcpar0`]
module"]
#[doc(alias = "MCETRCPAR0")]
pub type Mcetrcpar0 = crate::Reg<mcetrcpar0::Mcetrcpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrcpar0;
#[doc = "MCETRCPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrcpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrcpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrcpar1`]
module"]
#[doc(alias = "MCETRCPAR1")]
pub type Mcetrcpar1 = crate::Reg<mcetrcpar1::Mcetrcpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrcpar1;
#[doc = "RDCAPT0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdcapt0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdcapt0`]
module"]
#[doc(alias = "RDCAPT0")]
pub type Rdcapt0 = crate::Reg<rdcapt0::Rdcapt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rdcapt0;
#[doc = "RDCAPT1 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdcapt1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdcapt1`]
module"]
#[doc(alias = "RDCAPT1")]
pub type Rdcapt1 = crate::Reg<rdcapt1::Rdcapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rdcapt1;
#[doc = "FECAPT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fecapt0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fecapt0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fecapt0`]
module"]
#[doc(alias = "FECAPT0")]
pub type Fecapt0 = crate::Reg<fecapt0::Fecapt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fecapt0;
#[doc = "FECAPT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fecapt1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fecapt1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fecapt1`]
module"]
#[doc(alias = "FECAPT1")]
pub type Fecapt1 = crate::Reg<fecapt1::Fecapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fecapt1;
#[doc = "DSCAPT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dscapt0`]
module"]
#[doc(alias = "DSCAPT0")]
pub type Dscapt0 = crate::Reg<dscapt0::Dscapt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dscapt0;
#[doc = "DSCAPT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dscapt1`]
module"]
#[doc(alias = "DSCAPT1")]
pub type Dscapt1 = crate::Reg<dscapt1::Dscapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dscapt1;
#[doc = "DSCAPT2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dscapt2`]
module"]
#[doc(alias = "DSCAPT2")]
pub type Dscapt2 = crate::Reg<dscapt2::Dscapt2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dscapt2;
#[doc = "DSCAPT3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dscapt3`]
module"]
#[doc(alias = "DSCAPT3")]
pub type Dscapt3 = crate::Reg<dscapt3::Dscapt3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dscapt3;
#[doc = "DEMSWQU1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswqu1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswqu1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demswqu1`]
module"]
#[doc(alias = "DEMSWQU1")]
pub type Demswqu1 = crate::Reg<demswqu1::Demswqu1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demswqu1;
#[doc = "GPOCTRL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctrl0`]
module"]
#[doc(alias = "GPOCTRL0")]
pub type Gpoctrl0 = crate::Reg<gpoctrl0::Gpoctrl0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctrl0;
#[doc = "GPOCTRL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctrl1`]
module"]
#[doc(alias = "GPOCTRL1")]
pub type Gpoctrl1 = crate::Reg<gpoctrl1::Gpoctrl1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctrl1;
#[doc = "RFERSSI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferssi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rferssi`]
module"]
#[doc(alias = "RFERSSI")]
pub type Rferssi = crate::Reg<rferssi::RferssiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rferssi;
#[doc = "RFEMAXRSSI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfemaxrssi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfemaxrssi`]
module"]
#[doc(alias = "RFEMAXRSSI")]
pub type Rfemaxrssi = crate::Reg<rfemaxrssi::RfemaxrssiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfemaxrssi;
#[doc = "RFEDBGAIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedbgain::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfedbgain`]
module"]
#[doc(alias = "RFEDBGAIN")]
pub type Rfedbgain = crate::Reg<rfedbgain::RfedbgainSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfedbgain;
#[doc = "SYNC0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sync0`]
module"]
#[doc(alias = "SYNC0")]
pub type Sync0 = crate::Reg<sync0::Sync0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sync0;
#[doc = "SYNC1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sync1`]
module"]
#[doc(alias = "SYNC1")]
pub type Sync1 = crate::Reg<sync1::Sync1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sync1;
#[doc = "SYNC2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sync2`]
module"]
#[doc(alias = "SYNC2")]
pub type Sync2 = crate::Reg<sync2::Sync2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sync2;
#[doc = "SYNC3 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync3::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sync3`]
module"]
#[doc(alias = "SYNC3")]
pub type Sync3 = crate::Reg<sync3::Sync3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sync3;
#[doc = "STRB2 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb2::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strb2`]
module"]
#[doc(alias = "STRB2")]
pub type Strb2 = crate::Reg<strb2::Strb2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strb2;
#[doc = "DEMDSBU2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu2`]
module"]
#[doc(alias = "DEMDSBU2")]
pub type Demdsbu2 = crate::Reg<demdsbu2::Demdsbu2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu2;
#[doc = "DEMD2XB0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demd2xb0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demd2xb0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demd2xb0`]
module"]
#[doc(alias = "DEMD2XB0")]
pub type Demd2xb0 = crate::Reg<demd2xb0::Demd2xb0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demd2xb0;
#[doc = "DEMHDIS0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demhdis0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demhdis0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demhdis0`]
module"]
#[doc(alias = "DEMHDIS0")]
pub type Demhdis0 = crate::Reg<demhdis0::Demhdis0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demhdis0;
#[doc = "DEMCOHR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr0`]
module"]
#[doc(alias = "DEMCOHR0")]
pub type Demcohr0 = crate::Reg<demcohr0::Demcohr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr0;
#[doc = "DEMCOHR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr1`]
module"]
#[doc(alias = "DEMCOHR1")]
pub type Demcohr1 = crate::Reg<demcohr1::Demcohr1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr1;
#[doc = "DEMCOHR2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr2`]
module"]
#[doc(alias = "DEMCOHR2")]
pub type Demcohr2 = crate::Reg<demcohr2::Demcohr2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr2;
#[doc = "DEMCOHR3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr3`]
module"]
#[doc(alias = "DEMCOHR3")]
pub type Demcohr3 = crate::Reg<demcohr3::Demcohr3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr3;
#[doc = "DEMCOHR4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr4`]
module"]
#[doc(alias = "DEMCOHR4")]
pub type Demcohr4 = crate::Reg<demcohr4::Demcohr4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr4;
#[doc = "DEMCOHR5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr5`]
module"]
#[doc(alias = "DEMCOHR5")]
pub type Demcohr5 = crate::Reg<demcohr5::Demcohr5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr5;
#[doc = "DEMCOHR6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr6`]
module"]
#[doc(alias = "DEMCOHR6")]
pub type Demcohr6 = crate::Reg<demcohr6::Demcohr6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr6;
#[doc = "DEMCOHR7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr7`]
module"]
#[doc(alias = "DEMCOHR7")]
pub type Demcohr7 = crate::Reg<demcohr7::Demcohr7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr7;
#[doc = "DEMCOHR8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr8`]
module"]
#[doc(alias = "DEMCOHR8")]
pub type Demcohr8 = crate::Reg<demcohr8::Demcohr8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr8;
#[doc = "DEMCOHR9 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr9::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr9::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr9`]
module"]
#[doc(alias = "DEMCOHR9")]
pub type Demcohr9 = crate::Reg<demcohr9::Demcohr9Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr9;
#[doc = "BAUDCOMP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baudcomp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baudcomp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@baudcomp`]
module"]
#[doc(alias = "BAUDCOMP")]
pub type Baudcomp = crate::Reg<baudcomp::BaudcompSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod baudcomp;
#[doc = "DEMCMIX2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcmix2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcmix2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcmix2`]
module"]
#[doc(alias = "DEMCMIX2")]
pub type Demcmix2 = crate::Reg<demcmix2::Demcmix2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcmix2;
#[doc = "DEMFB2P0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfb2p0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfb2p0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfb2p0`]
module"]
#[doc(alias = "DEMFB2P0")]
pub type Demfb2p0 = crate::Reg<demfb2p0::Demfb2p0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfb2p0;
#[doc = "DEMFB2P1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfb2p1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfb2p1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfb2p1`]
module"]
#[doc(alias = "DEMFB2P1")]
pub type Demfb2p1 = crate::Reg<demfb2p1::Demfb2p1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfb2p1;
#[doc = "DEMFB2P2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfb2p2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfb2p2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfb2p2`]
module"]
#[doc(alias = "DEMFB2P2")]
pub type Demfb2p2 = crate::Reg<demfb2p2::Demfb2p2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfb2p2;
#[doc = "DEMDSBU0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu0`]
module"]
#[doc(alias = "DEMDSBU0")]
pub type Demdsbu0 = crate::Reg<demdsbu0::Demdsbu0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu0;
#[doc = "DEMDSBU1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu1`]
module"]
#[doc(alias = "DEMDSBU1")]
pub type Demdsbu1 = crate::Reg<demdsbu1::Demdsbu1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu1;
#[doc = "DEMDSBU3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu3`]
module"]
#[doc(alias = "DEMDSBU3")]
pub type Demdsbu3 = crate::Reg<demdsbu3::Demdsbu3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu3;
#[doc = "DEMPHAC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac0`]
module"]
#[doc(alias = "DEMPHAC0")]
pub type Demphac0 = crate::Reg<demphac0::Demphac0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac0;
#[doc = "DEMPHAC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac1`]
module"]
#[doc(alias = "DEMPHAC1")]
pub type Demphac1 = crate::Reg<demphac1::Demphac1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac1;
#[doc = "DEMPHAC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac2`]
module"]
#[doc(alias = "DEMPHAC2")]
pub type Demphac2 = crate::Reg<demphac2::Demphac2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac2;
#[doc = "DEMPHAC3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac3`]
module"]
#[doc(alias = "DEMPHAC3")]
pub type Demphac3 = crate::Reg<demphac3::Demphac3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac3;
#[doc = "DEMPHAC4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac4`]
module"]
#[doc(alias = "DEMPHAC4")]
pub type Demphac4 = crate::Reg<demphac4::Demphac4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac4;
#[doc = "DEMPHAC5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac5`]
module"]
#[doc(alias = "DEMPHAC5")]
pub type Demphac5 = crate::Reg<demphac5::Demphac5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac5;
#[doc = "DEMPHAC6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac6`]
module"]
#[doc(alias = "DEMPHAC6")]
pub type Demphac6 = crate::Reg<demphac6::Demphac6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac6;
#[doc = "DEMPHAC7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac7`]
module"]
#[doc(alias = "DEMPHAC7")]
pub type Demphac7 = crate::Reg<demphac7::Demphac7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac7;
#[doc = "DEMPHAC8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac8`]
module"]
#[doc(alias = "DEMPHAC8")]
pub type Demphac8 = crate::Reg<demphac8::Demphac8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac8;
#[doc = "DEMPHAC9 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac9::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac9::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac9`]
module"]
#[doc(alias = "DEMPHAC9")]
pub type Demphac9 = crate::Reg<demphac9::Demphac9Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac9;
#[doc = "DEMC1BEREF4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref4`]
module"]
#[doc(alias = "DEMC1BEREF4")]
pub type Demc1beref4 = crate::Reg<demc1beref4::Demc1beref4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref4;
#[doc = "DEMC1BEREF5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref5`]
module"]
#[doc(alias = "DEMC1BEREF5")]
pub type Demc1beref5 = crate::Reg<demc1beref5::Demc1beref5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref5;
#[doc = "DEMC1BEREF6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref6`]
module"]
#[doc(alias = "DEMC1BEREF6")]
pub type Demc1beref6 = crate::Reg<demc1beref6::Demc1beref6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref6;
#[doc = "DEMC1BEREF7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref7`]
module"]
#[doc(alias = "DEMC1BEREF7")]
pub type Demc1beref7 = crate::Reg<demc1beref7::Demc1beref7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref7;
#[doc = "DEMC1BE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be3`]
module"]
#[doc(alias = "DEMC1BE3")]
pub type Demc1be3 = crate::Reg<demc1be3::Demc1be3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be3;
#[doc = "DEMC1BE4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be4`]
module"]
#[doc(alias = "DEMC1BE4")]
pub type Demc1be4 = crate::Reg<demc1be4::Demc1be4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be4;
#[doc = "DEMC1BE5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be5`]
module"]
#[doc(alias = "DEMC1BE5")]
pub type Demc1be5 = crate::Reg<demc1be5::Demc1be5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be5;
#[doc = "DEMC1BE6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be6`]
module"]
#[doc(alias = "DEMC1BE6")]
pub type Demc1be6 = crate::Reg<demc1be6::Demc1be6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be6;
#[doc = "DEMC1BE7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be7`]
module"]
#[doc(alias = "DEMC1BE7")]
pub type Demc1be7 = crate::Reg<demc1be7::Demc1be7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be7;
#[doc = "DEMC1BE8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be8`]
module"]
#[doc(alias = "DEMC1BE8")]
pub type Demc1be8 = crate::Reg<demc1be8::Demc1be8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be8;
#[doc = "DEMC1BE9 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be9::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be9::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be9`]
module"]
#[doc(alias = "DEMC1BE9")]
pub type Demc1be9 = crate::Reg<demc1be9::Demc1be9Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be9;
#[doc = "DEMC1BE10 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be10::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be10::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be10`]
module"]
#[doc(alias = "DEMC1BE10")]
pub type Demc1be10 = crate::Reg<demc1be10::Demc1be10Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be10;
#[doc = "DEMC1BE11 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be11::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be11::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be11`]
module"]
#[doc(alias = "DEMC1BE11")]
pub type Demc1be11 = crate::Reg<demc1be11::Demc1be11Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be11;
#[doc = "DEMC1BE12 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be12::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be12::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be12`]
module"]
#[doc(alias = "DEMC1BE12")]
pub type Demc1be12 = crate::Reg<demc1be12::Demc1be12Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be12;
#[doc = "DEMC1BE13 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be13::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be13::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be13`]
module"]
#[doc(alias = "DEMC1BE13")]
pub type Demc1be13 = crate::Reg<demc1be13::Demc1be13Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be13;
#[doc = "DEMC1BE14 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be14::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be14::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be14`]
module"]
#[doc(alias = "DEMC1BE14")]
pub type Demc1be14 = crate::Reg<demc1be14::Demc1be14Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be14;
#[doc = "DEMC1BE15 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be15::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be15::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be15`]
module"]
#[doc(alias = "DEMC1BE15")]
pub type Demc1be15 = crate::Reg<demc1be15::Demc1be15Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be15;
#[doc = "DEMC1BE20 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be20::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be20::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be20`]
module"]
#[doc(alias = "DEMC1BE20")]
pub type Demc1be20 = crate::Reg<demc1be20::Demc1be20Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be20;
#[doc = "EVT3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evt3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt3`]
module"]
#[doc(alias = "EVT3")]
pub type Evt3 = crate::Reg<evt3::Evt3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt3;
#[doc = "EVTMSK3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk3`]
module"]
#[doc(alias = "EVTMSK3")]
pub type Evtmsk3 = crate::Reg<evtmsk3::Evtmsk3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk3;
#[doc = "EVTCLR3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtclr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr3`]
module"]
#[doc(alias = "EVTCLR3")]
pub type Evtclr3 = crate::Reg<evtclr3::Evtclr3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr3;
