#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    enable: Enable,
    fwsrc: Fwsrc,
    init: Init,
    pdreq: Pdreq,
    evt0: Evt0,
    evt1: Evt1,
    evtmsk0: Evtmsk0,
    evtmsk1: Evtmsk1,
    evtclr0: Evtclr0,
    evtclr1: Evtclr1,
    hfxtstat: Hfxtstat,
    _reserved11: [u8; 0x04],
    rfstate: Rfstate,
    _reserved12: [u8; 0x04],
    spin: Spin,
    _reserved13: [u8; 0x0c],
    api: Api,
    cmdpar0: Cmdpar0,
    cmdpar1: Cmdpar1,
    msgbox: Msgbox,
    mcedatout0: Mcedatout0,
    mcedatin0: Mcedatin0,
    mcecmdout: Mcecmdout,
    mcecmdin: Mcecmdin,
    pbedatout1: Pbedatout1,
    pbedatout0: Pbedatout0,
    pbedatin0: Pbedatin0,
    pbecmdout: Pbecmdout,
    pbecmdin: Pbecmdin,
    strb: Strb,
    _reserved27: [u8; 0x04],
    magnthrcfg: Magnthrcfg,
    magnthr: Magnthr,
    rssioffset: Rssioffset,
    gainctl: Gainctl,
    magnctl0: Magnctl0,
    magnctl1: Magnctl1,
    spare0: Spare0,
    spare1: Spare1,
    spare2: Spare2,
    spare3: Spare3,
    spare4: Spare4,
    spare5: Spare5,
    lna: Lna,
    ifamprfldo: Ifamprfldo,
    pa0: Pa0,
    ulna: Ulna,
    ifadc0: Ifadc0,
    ifadc1: Ifadc1,
    ifadclf: Ifadclf,
    ifadcquant: Ifadcquant,
    ifadcaldo: Ifadcaldo,
    ifadcdldo: Ifadcdldo,
    ifadctst: Ifadctst,
    atstrefl: Atstrefl,
    atstrefh: Atstrefh,
    dco: Dco,
    div: Div,
    divldo: Divldo,
    tdcldo: Tdcldo,
    dcoldo0: Dcoldo0,
    dcoldo1: Dcoldo1,
    pre0: Pre0,
    pre1: Pre1,
    pre2: Pre2,
    pre3: Pre3,
    cal0: Cal0,
    cal1: Cal1,
    cal2: Cal2,
    cal3: Cal3,
    misc0: Misc0,
    misc1: Misc1,
    lf0: Lf0,
    lf1: Lf1,
    phedisc: Phedisc,
    phinit: Phinit,
    pllmon0: Pllmon0,
    pllmon1: Pllmon1,
    mod0: Mod0,
    mod1: Mod1,
    dtx0: Dtx0,
    dtx1: Dtx1,
    dtx2: Dtx2,
    dtx3: Dtx3,
    dtx4: Dtx4,
    dtx5: Dtx5,
    dtx6: Dtx6,
    dtx7: Dtx7,
    dtx8: Dtx8,
    dtx9: Dtx9,
    dtx10: Dtx10,
    dtx11: Dtx11,
    pllm0l: Pllm0l,
    pllm0h: Pllm0h,
    pllm1l: Pllm1l,
    pllm1h: Pllm1h,
    calmcrs: Calmcrs,
    calmmid: Calmmid,
    refdiv: Refdiv,
    _reserved95: [u8; 0x04],
    dloctl0: Dloctl0,
    _reserved96: [u8; 0x04],
    dloctl1: Dloctl1,
    _reserved97: [u8; 0x04],
    dcoovr0: Dcoovr0,
    dcoovr1: Dcoovr1,
    dtst: Dtst,
    dloev: Dloev,
    dtstrd: Dtstrd,
    _reserved102: [u8; 0x04],
    fdcospanlsb: Fdcospanlsb,
    fdcospanmsb: Fdcospanmsb,
    tdccal: Tdccal,
    tdccallow: Tdccallow,
    tdccalhigh: Tdccalhigh,
    tdcodet: Tdcodet,
    calres: Calres,
    gpi: Gpi,
    mathaccelin: Mathaccelin,
    lin2logout: Lin2logout,
    divby3out: Divby3out,
    timctl: Timctl,
    timinc: Timinc,
    timper: Timper,
    timcnt: Timcnt,
    timcapt: Timcapt,
    trcctrl: Trcctrl,
    trcstat: Trcstat,
    trccmd: Trccmd,
    trcpar0: Trcpar0,
    trcpar1: Trcpar1,
    gpoctl: Gpoctl,
    anaisoctl: Anaisoctl,
    divctl: Divctl,
    rxctrl: Rxctrl,
    magnacc0: Magnacc0,
    magnacc1: Magnacc1,
    rssi: Rssi,
    rssimax: Rssimax,
    rfgain: Rfgain,
    ifadcstat: Ifadcstat,
    divsta: Divsta,
    dividendl: Dividendl,
    dividendh: Dividendh,
    divisorl: Divisorl,
    divisorh: Divisorh,
    quotientl: Quotientl,
    quotienth: Quotienth,
    productl: Productl,
    producth: Producth,
    multsta: Multsta,
    _reserved143: [u8; 0x04],
    multcfg: Multcfg,
    pa1: Pa1,
    pa2: Pa2,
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
    pub const fn pdreq(&self) -> &Pdreq {
        &self.pdreq
    }
    #[doc = "0x10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt0(&self) -> &Evt0 {
        &self.evt0
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt1(&self) -> &Evt1 {
        &self.evt1
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk0(&self) -> &Evtmsk0 {
        &self.evtmsk0
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk1(&self) -> &Evtmsk1 {
        &self.evtmsk1
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr0(&self) -> &Evtclr0 {
        &self.evtclr0
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr1(&self) -> &Evtclr1 {
        &self.evtclr1
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn hfxtstat(&self) -> &Hfxtstat {
        &self.hfxtstat
    }
    #[doc = "0x30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfstate(&self) -> &Rfstate {
        &self.rfstate
    }
    #[doc = "0x38 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spin(&self) -> &Spin {
        &self.spin
    }
    #[doc = "0x48 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn api(&self) -> &Api {
        &self.api
    }
    #[doc = "0x4c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar0(&self) -> &Cmdpar0 {
        &self.cmdpar0
    }
    #[doc = "0x50 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar1(&self) -> &Cmdpar1 {
        &self.cmdpar1
    }
    #[doc = "0x54 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn msgbox(&self) -> &Msgbox {
        &self.msgbox
    }
    #[doc = "0x58 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatout0(&self) -> &Mcedatout0 {
        &self.mcedatout0
    }
    #[doc = "0x5c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatin0(&self) -> &Mcedatin0 {
        &self.mcedatin0
    }
    #[doc = "0x60 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcecmdout(&self) -> &Mcecmdout {
        &self.mcecmdout
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcecmdin(&self) -> &Mcecmdin {
        &self.mcecmdin
    }
    #[doc = "0x68 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatout1(&self) -> &Pbedatout1 {
        &self.pbedatout1
    }
    #[doc = "0x6c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatout0(&self) -> &Pbedatout0 {
        &self.pbedatout0
    }
    #[doc = "0x70 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatin0(&self) -> &Pbedatin0 {
        &self.pbedatin0
    }
    #[doc = "0x74 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbecmdout(&self) -> &Pbecmdout {
        &self.pbecmdout
    }
    #[doc = "0x78 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbecmdin(&self) -> &Pbecmdin {
        &self.pbecmdin
    }
    #[doc = "0x7c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb(&self) -> &Strb {
        &self.strb
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnthrcfg(&self) -> &Magnthrcfg {
        &self.magnthrcfg
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnthr(&self) -> &Magnthr {
        &self.magnthr
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rssioffset(&self) -> &Rssioffset {
        &self.rssioffset
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gainctl(&self) -> &Gainctl {
        &self.gainctl
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnctl0(&self) -> &Magnctl0 {
        &self.magnctl0
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnctl1(&self) -> &Magnctl1 {
        &self.magnctl1
    }
    #[doc = "0x9c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare0(&self) -> &Spare0 {
        &self.spare0
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare1(&self) -> &Spare1 {
        &self.spare1
    }
    #[doc = "0xa4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare2(&self) -> &Spare2 {
        &self.spare2
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare3(&self) -> &Spare3 {
        &self.spare3
    }
    #[doc = "0xac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare4(&self) -> &Spare4 {
        &self.spare4
    }
    #[doc = "0xb0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare5(&self) -> &Spare5 {
        &self.spare5
    }
    #[doc = "0xb4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lna(&self) -> &Lna {
        &self.lna
    }
    #[doc = "0xb8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifamprfldo(&self) -> &Ifamprfldo {
        &self.ifamprfldo
    }
    #[doc = "0xbc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pa0(&self) -> &Pa0 {
        &self.pa0
    }
    #[doc = "0xc0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ulna(&self) -> &Ulna {
        &self.ulna
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadc0(&self) -> &Ifadc0 {
        &self.ifadc0
    }
    #[doc = "0xc8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadc1(&self) -> &Ifadc1 {
        &self.ifadc1
    }
    #[doc = "0xcc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadclf(&self) -> &Ifadclf {
        &self.ifadclf
    }
    #[doc = "0xd0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadcquant(&self) -> &Ifadcquant {
        &self.ifadcquant
    }
    #[doc = "0xd4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadcaldo(&self) -> &Ifadcaldo {
        &self.ifadcaldo
    }
    #[doc = "0xd8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadcdldo(&self) -> &Ifadcdldo {
        &self.ifadcdldo
    }
    #[doc = "0xdc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadctst(&self) -> &Ifadctst {
        &self.ifadctst
    }
    #[doc = "0xe0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn atstrefl(&self) -> &Atstrefl {
        &self.atstrefl
    }
    #[doc = "0xe4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn atstrefh(&self) -> &Atstrefh {
        &self.atstrefh
    }
    #[doc = "0xe8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dco(&self) -> &Dco {
        &self.dco
    }
    #[doc = "0xec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn div(&self) -> &Div {
        &self.div
    }
    #[doc = "0xf0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divldo(&self) -> &Divldo {
        &self.divldo
    }
    #[doc = "0xf4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdcldo(&self) -> &Tdcldo {
        &self.tdcldo
    }
    #[doc = "0xf8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dcoldo0(&self) -> &Dcoldo0 {
        &self.dcoldo0
    }
    #[doc = "0xfc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dcoldo1(&self) -> &Dcoldo1 {
        &self.dcoldo1
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pre0(&self) -> &Pre0 {
        &self.pre0
    }
    #[doc = "0x104 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pre1(&self) -> &Pre1 {
        &self.pre1
    }
    #[doc = "0x108 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pre2(&self) -> &Pre2 {
        &self.pre2
    }
    #[doc = "0x10c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pre3(&self) -> &Pre3 {
        &self.pre3
    }
    #[doc = "0x110 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cal0(&self) -> &Cal0 {
        &self.cal0
    }
    #[doc = "0x114 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cal1(&self) -> &Cal1 {
        &self.cal1
    }
    #[doc = "0x118 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cal2(&self) -> &Cal2 {
        &self.cal2
    }
    #[doc = "0x11c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cal3(&self) -> &Cal3 {
        &self.cal3
    }
    #[doc = "0x120 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn misc0(&self) -> &Misc0 {
        &self.misc0
    }
    #[doc = "0x124 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn misc1(&self) -> &Misc1 {
        &self.misc1
    }
    #[doc = "0x128 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lf0(&self) -> &Lf0 {
        &self.lf0
    }
    #[doc = "0x12c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lf1(&self) -> &Lf1 {
        &self.lf1
    }
    #[doc = "0x130 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phedisc(&self) -> &Phedisc {
        &self.phedisc
    }
    #[doc = "0x134 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phinit(&self) -> &Phinit {
        &self.phinit
    }
    #[doc = "0x138 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllmon0(&self) -> &Pllmon0 {
        &self.pllmon0
    }
    #[doc = "0x13c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllmon1(&self) -> &Pllmon1 {
        &self.pllmon1
    }
    #[doc = "0x140 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mod0(&self) -> &Mod0 {
        &self.mod0
    }
    #[doc = "0x144 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mod1(&self) -> &Mod1 {
        &self.mod1
    }
    #[doc = "0x148 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx0(&self) -> &Dtx0 {
        &self.dtx0
    }
    #[doc = "0x14c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx1(&self) -> &Dtx1 {
        &self.dtx1
    }
    #[doc = "0x150 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx2(&self) -> &Dtx2 {
        &self.dtx2
    }
    #[doc = "0x154 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx3(&self) -> &Dtx3 {
        &self.dtx3
    }
    #[doc = "0x158 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx4(&self) -> &Dtx4 {
        &self.dtx4
    }
    #[doc = "0x15c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx5(&self) -> &Dtx5 {
        &self.dtx5
    }
    #[doc = "0x160 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx6(&self) -> &Dtx6 {
        &self.dtx6
    }
    #[doc = "0x164 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx7(&self) -> &Dtx7 {
        &self.dtx7
    }
    #[doc = "0x168 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx8(&self) -> &Dtx8 {
        &self.dtx8
    }
    #[doc = "0x16c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx9(&self) -> &Dtx9 {
        &self.dtx9
    }
    #[doc = "0x170 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx10(&self) -> &Dtx10 {
        &self.dtx10
    }
    #[doc = "0x174 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx11(&self) -> &Dtx11 {
        &self.dtx11
    }
    #[doc = "0x178 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllm0l(&self) -> &Pllm0l {
        &self.pllm0l
    }
    #[doc = "0x17c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllm0h(&self) -> &Pllm0h {
        &self.pllm0h
    }
    #[doc = "0x180 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllm1l(&self) -> &Pllm1l {
        &self.pllm1l
    }
    #[doc = "0x184 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllm1h(&self) -> &Pllm1h {
        &self.pllm1h
    }
    #[doc = "0x188 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn calmcrs(&self) -> &Calmcrs {
        &self.calmcrs
    }
    #[doc = "0x18c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn calmmid(&self) -> &Calmmid {
        &self.calmmid
    }
    #[doc = "0x190 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn refdiv(&self) -> &Refdiv {
        &self.refdiv
    }
    #[doc = "0x198 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dloctl0(&self) -> &Dloctl0 {
        &self.dloctl0
    }
    #[doc = "0x1a0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dloctl1(&self) -> &Dloctl1 {
        &self.dloctl1
    }
    #[doc = "0x1a8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dcoovr0(&self) -> &Dcoovr0 {
        &self.dcoovr0
    }
    #[doc = "0x1ac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dcoovr1(&self) -> &Dcoovr1 {
        &self.dcoovr1
    }
    #[doc = "0x1b0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtst(&self) -> &Dtst {
        &self.dtst
    }
    #[doc = "0x1b4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dloev(&self) -> &Dloev {
        &self.dloev
    }
    #[doc = "0x1b8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtstrd(&self) -> &Dtstrd {
        &self.dtstrd
    }
    #[doc = "0x1c0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fdcospanlsb(&self) -> &Fdcospanlsb {
        &self.fdcospanlsb
    }
    #[doc = "0x1c4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fdcospanmsb(&self) -> &Fdcospanmsb {
        &self.fdcospanmsb
    }
    #[doc = "0x1c8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdccal(&self) -> &Tdccal {
        &self.tdccal
    }
    #[doc = "0x1cc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdccallow(&self) -> &Tdccallow {
        &self.tdccallow
    }
    #[doc = "0x1d0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdccalhigh(&self) -> &Tdccalhigh {
        &self.tdccalhigh
    }
    #[doc = "0x1d4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdcodet(&self) -> &Tdcodet {
        &self.tdcodet
    }
    #[doc = "0x1d8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn calres(&self) -> &Calres {
        &self.calres
    }
    #[doc = "0x1dc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpi(&self) -> &Gpi {
        &self.gpi
    }
    #[doc = "0x1e0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mathaccelin(&self) -> &Mathaccelin {
        &self.mathaccelin
    }
    #[doc = "0x1e4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lin2logout(&self) -> &Lin2logout {
        &self.lin2logout
    }
    #[doc = "0x1e8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divby3out(&self) -> &Divby3out {
        &self.divby3out
    }
    #[doc = "0x1ec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl(&self) -> &Timctl {
        &self.timctl
    }
    #[doc = "0x1f0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timinc(&self) -> &Timinc {
        &self.timinc
    }
    #[doc = "0x1f4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper(&self) -> &Timper {
        &self.timper
    }
    #[doc = "0x1f8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcnt(&self) -> &Timcnt {
        &self.timcnt
    }
    #[doc = "0x1fc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt(&self) -> &Timcapt {
        &self.timcapt
    }
    #[doc = "0x200 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcctrl(&self) -> &Trcctrl {
        &self.trcctrl
    }
    #[doc = "0x204 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcstat(&self) -> &Trcstat {
        &self.trcstat
    }
    #[doc = "0x208 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trccmd(&self) -> &Trccmd {
        &self.trccmd
    }
    #[doc = "0x20c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar0(&self) -> &Trcpar0 {
        &self.trcpar0
    }
    #[doc = "0x210 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar1(&self) -> &Trcpar1 {
        &self.trcpar1
    }
    #[doc = "0x214 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctl(&self) -> &Gpoctl {
        &self.gpoctl
    }
    #[doc = "0x218 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn anaisoctl(&self) -> &Anaisoctl {
        &self.anaisoctl
    }
    #[doc = "0x21c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divctl(&self) -> &Divctl {
        &self.divctl
    }
    #[doc = "0x220 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxctrl(&self) -> &Rxctrl {
        &self.rxctrl
    }
    #[doc = "0x224 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnacc0(&self) -> &Magnacc0 {
        &self.magnacc0
    }
    #[doc = "0x228 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnacc1(&self) -> &Magnacc1 {
        &self.magnacc1
    }
    #[doc = "0x22c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rssi(&self) -> &Rssi {
        &self.rssi
    }
    #[doc = "0x230 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rssimax(&self) -> &Rssimax {
        &self.rssimax
    }
    #[doc = "0x234 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfgain(&self) -> &Rfgain {
        &self.rfgain
    }
    #[doc = "0x238 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadcstat(&self) -> &Ifadcstat {
        &self.ifadcstat
    }
    #[doc = "0x23c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divsta(&self) -> &Divsta {
        &self.divsta
    }
    #[doc = "0x240 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dividendl(&self) -> &Dividendl {
        &self.dividendl
    }
    #[doc = "0x244 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dividendh(&self) -> &Dividendh {
        &self.dividendh
    }
    #[doc = "0x248 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divisorl(&self) -> &Divisorl {
        &self.divisorl
    }
    #[doc = "0x24c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divisorh(&self) -> &Divisorh {
        &self.divisorh
    }
    #[doc = "0x250 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn quotientl(&self) -> &Quotientl {
        &self.quotientl
    }
    #[doc = "0x254 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn quotienth(&self) -> &Quotienth {
        &self.quotienth
    }
    #[doc = "0x258 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn productl(&self) -> &Productl {
        &self.productl
    }
    #[doc = "0x25c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn producth(&self) -> &Producth {
        &self.producth
    }
    #[doc = "0x260 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn multsta(&self) -> &Multsta {
        &self.multsta
    }
    #[doc = "0x268 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn multcfg(&self) -> &Multcfg {
        &self.multcfg
    }
    #[doc = "0x26c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pa1(&self) -> &Pa1 {
        &self.pa1
    }
    #[doc = "0x270 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pa2(&self) -> &Pa2 {
        &self.pa2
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
#[doc = "PDREQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pdreq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdreq`]
module"]
#[doc(alias = "PDREQ")]
pub type Pdreq = crate::Reg<pdreq::PdreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pdreq;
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
#[doc = "HFXTSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hfxtstat`]
module"]
#[doc(alias = "HFXTSTAT")]
pub type Hfxtstat = crate::Reg<hfxtstat::HfxtstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod hfxtstat;
#[doc = "RFSTATE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfstate::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfstate::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfstate`]
module"]
#[doc(alias = "RFSTATE")]
pub type Rfstate = crate::Reg<rfstate::RfstateSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfstate;
#[doc = "SPIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spin::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spin`]
module"]
#[doc(alias = "SPIN")]
pub type Spin = crate::Reg<spin::SpinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spin;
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
#[doc = "MSGBOX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`msgbox::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@msgbox`]
module"]
#[doc(alias = "MSGBOX")]
pub type Msgbox = crate::Reg<msgbox::MsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod msgbox;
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
#[doc = "PBEDATOUT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatout1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatout1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbedatout1`]
module"]
#[doc(alias = "PBEDATOUT1")]
pub type Pbedatout1 = crate::Reg<pbedatout1::Pbedatout1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbedatout1;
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
#[doc = "STRB (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strb`]
module"]
#[doc(alias = "STRB")]
pub type Strb = crate::Reg<strb::StrbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strb;
#[doc = "MAGNTHRCFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnthrcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnthrcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnthrcfg`]
module"]
#[doc(alias = "MAGNTHRCFG")]
pub type Magnthrcfg = crate::Reg<magnthrcfg::MagnthrcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnthrcfg;
#[doc = "MAGNTHR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnthr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnthr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnthr`]
module"]
#[doc(alias = "MAGNTHR")]
pub type Magnthr = crate::Reg<magnthr::MagnthrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnthr;
#[doc = "RSSIOFFSET (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssioffset::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rssioffset::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rssioffset`]
module"]
#[doc(alias = "RSSIOFFSET")]
pub type Rssioffset = crate::Reg<rssioffset::RssioffsetSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rssioffset;
#[doc = "GAINCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gainctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gainctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gainctl`]
module"]
#[doc(alias = "GAINCTL")]
pub type Gainctl = crate::Reg<gainctl::GainctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gainctl;
#[doc = "MAGNCTL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnctl0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnctl0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnctl0`]
module"]
#[doc(alias = "MAGNCTL0")]
pub type Magnctl0 = crate::Reg<magnctl0::Magnctl0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnctl0;
#[doc = "MAGNCTL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnctl1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnctl1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnctl1`]
module"]
#[doc(alias = "MAGNCTL1")]
pub type Magnctl1 = crate::Reg<magnctl1::Magnctl1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnctl1;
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
#[doc = "SPARE4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare4`]
module"]
#[doc(alias = "SPARE4")]
pub type Spare4 = crate::Reg<spare4::Spare4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare4;
#[doc = "SPARE5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare5`]
module"]
#[doc(alias = "SPARE5")]
pub type Spare5 = crate::Reg<spare5::Spare5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare5;
#[doc = "LNA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lna::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lna::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lna`]
module"]
#[doc(alias = "LNA")]
pub type Lna = crate::Reg<lna::LnaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lna;
#[doc = "IFAMPRFLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifamprfldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifamprfldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifamprfldo`]
module"]
#[doc(alias = "IFAMPRFLDO")]
pub type Ifamprfldo = crate::Reg<ifamprfldo::IfamprfldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifamprfldo;
#[doc = "PA0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa0`]
module"]
#[doc(alias = "PA0")]
pub type Pa0 = crate::Reg<pa0::Pa0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pa0;
#[doc = "ULNA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ulna::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ulna::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ulna`]
module"]
#[doc(alias = "ULNA")]
pub type Ulna = crate::Reg<ulna::UlnaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ulna;
#[doc = "IFADC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadc0`]
module"]
#[doc(alias = "IFADC0")]
pub type Ifadc0 = crate::Reg<ifadc0::Ifadc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadc0;
#[doc = "IFADC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadc1`]
module"]
#[doc(alias = "IFADC1")]
pub type Ifadc1 = crate::Reg<ifadc1::Ifadc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadc1;
#[doc = "IFADCLF (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadclf::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadclf::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadclf`]
module"]
#[doc(alias = "IFADCLF")]
pub type Ifadclf = crate::Reg<ifadclf::IfadclfSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadclf;
#[doc = "IFADCQUANT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcquant::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcquant::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadcquant`]
module"]
#[doc(alias = "IFADCQUANT")]
pub type Ifadcquant = crate::Reg<ifadcquant::IfadcquantSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadcquant;
#[doc = "IFADCALDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcaldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcaldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadcaldo`]
module"]
#[doc(alias = "IFADCALDO")]
pub type Ifadcaldo = crate::Reg<ifadcaldo::IfadcaldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadcaldo;
#[doc = "IFADCDLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcdldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcdldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadcdldo`]
module"]
#[doc(alias = "IFADCDLDO")]
pub type Ifadcdldo = crate::Reg<ifadcdldo::IfadcdldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadcdldo;
#[doc = "IFADCTST (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadctst::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadctst::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadctst`]
module"]
#[doc(alias = "IFADCTST")]
pub type Ifadctst = crate::Reg<ifadctst::IfadctstSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadctst;
#[doc = "ATSTREFL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atstrefl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atstrefl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@atstrefl`]
module"]
#[doc(alias = "ATSTREFL")]
pub type Atstrefl = crate::Reg<atstrefl::AtstreflSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod atstrefl;
#[doc = "ATSTREFH (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atstrefh::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atstrefh::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@atstrefh`]
module"]
#[doc(alias = "ATSTREFH")]
pub type Atstrefh = crate::Reg<atstrefh::AtstrefhSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod atstrefh;
#[doc = "DCO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dco::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dco::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dco`]
module"]
#[doc(alias = "DCO")]
pub type Dco = crate::Reg<dco::DcoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dco;
#[doc = "DIV (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`div::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`div::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@div`]
module"]
#[doc(alias = "DIV")]
pub type Div = crate::Reg<div::DivSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod div;
#[doc = "DIVLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divldo`]
module"]
#[doc(alias = "DIVLDO")]
pub type Divldo = crate::Reg<divldo::DivldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divldo;
#[doc = "TDCLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdcldo`]
module"]
#[doc(alias = "TDCLDO")]
pub type Tdcldo = crate::Reg<tdcldo::TdcldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdcldo;
#[doc = "DCOLDO0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoldo0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoldo0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcoldo0`]
module"]
#[doc(alias = "DCOLDO0")]
pub type Dcoldo0 = crate::Reg<dcoldo0::Dcoldo0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dcoldo0;
#[doc = "DCOLDO1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoldo1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoldo1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcoldo1`]
module"]
#[doc(alias = "DCOLDO1")]
pub type Dcoldo1 = crate::Reg<dcoldo1::Dcoldo1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dcoldo1;
#[doc = "PRE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pre0`]
module"]
#[doc(alias = "PRE0")]
pub type Pre0 = crate::Reg<pre0::Pre0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pre0;
#[doc = "PRE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pre1`]
module"]
#[doc(alias = "PRE1")]
pub type Pre1 = crate::Reg<pre1::Pre1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pre1;
#[doc = "PRE2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pre2`]
module"]
#[doc(alias = "PRE2")]
pub type Pre2 = crate::Reg<pre2::Pre2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pre2;
#[doc = "PRE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pre3`]
module"]
#[doc(alias = "PRE3")]
pub type Pre3 = crate::Reg<pre3::Pre3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pre3;
#[doc = "CAL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cal0`]
module"]
#[doc(alias = "CAL0")]
pub type Cal0 = crate::Reg<cal0::Cal0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cal0;
#[doc = "CAL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cal1`]
module"]
#[doc(alias = "CAL1")]
pub type Cal1 = crate::Reg<cal1::Cal1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cal1;
#[doc = "CAL2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cal2`]
module"]
#[doc(alias = "CAL2")]
pub type Cal2 = crate::Reg<cal2::Cal2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cal2;
#[doc = "CAL3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cal3`]
module"]
#[doc(alias = "CAL3")]
pub type Cal3 = crate::Reg<cal3::Cal3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cal3;
#[doc = "MISC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`misc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`misc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@misc0`]
module"]
#[doc(alias = "MISC0")]
pub type Misc0 = crate::Reg<misc0::Misc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod misc0;
#[doc = "MISC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`misc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`misc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@misc1`]
module"]
#[doc(alias = "MISC1")]
pub type Misc1 = crate::Reg<misc1::Misc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod misc1;
#[doc = "LF0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lf0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lf0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lf0`]
module"]
#[doc(alias = "LF0")]
pub type Lf0 = crate::Reg<lf0::Lf0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lf0;
#[doc = "LF1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lf1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lf1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lf1`]
module"]
#[doc(alias = "LF1")]
pub type Lf1 = crate::Reg<lf1::Lf1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lf1;
#[doc = "PHEDISC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phedisc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phedisc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phedisc`]
module"]
#[doc(alias = "PHEDISC")]
pub type Phedisc = crate::Reg<phedisc::PhediscSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phedisc;
#[doc = "PHINIT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phinit::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phinit::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phinit`]
module"]
#[doc(alias = "PHINIT")]
pub type Phinit = crate::Reg<phinit::PhinitSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phinit;
#[doc = "PLLMON0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllmon0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllmon0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllmon0`]
module"]
#[doc(alias = "PLLMON0")]
pub type Pllmon0 = crate::Reg<pllmon0::Pllmon0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllmon0;
#[doc = "PLLMON1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllmon1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllmon1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllmon1`]
module"]
#[doc(alias = "PLLMON1")]
pub type Pllmon1 = crate::Reg<pllmon1::Pllmon1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllmon1;
#[doc = "MOD0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mod0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mod0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mod0`]
module"]
#[doc(alias = "MOD0")]
pub type Mod0 = crate::Reg<mod0::Mod0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mod0;
#[doc = "MOD1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mod1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mod1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mod1`]
module"]
#[doc(alias = "MOD1")]
pub type Mod1 = crate::Reg<mod1::Mod1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mod1;
#[doc = "DTX0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx0`]
module"]
#[doc(alias = "DTX0")]
pub type Dtx0 = crate::Reg<dtx0::Dtx0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx0;
#[doc = "DTX1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx1`]
module"]
#[doc(alias = "DTX1")]
pub type Dtx1 = crate::Reg<dtx1::Dtx1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx1;
#[doc = "DTX2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx2`]
module"]
#[doc(alias = "DTX2")]
pub type Dtx2 = crate::Reg<dtx2::Dtx2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx2;
#[doc = "DTX3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx3`]
module"]
#[doc(alias = "DTX3")]
pub type Dtx3 = crate::Reg<dtx3::Dtx3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx3;
#[doc = "DTX4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx4`]
module"]
#[doc(alias = "DTX4")]
pub type Dtx4 = crate::Reg<dtx4::Dtx4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx4;
#[doc = "DTX5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx5`]
module"]
#[doc(alias = "DTX5")]
pub type Dtx5 = crate::Reg<dtx5::Dtx5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx5;
#[doc = "DTX6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx6`]
module"]
#[doc(alias = "DTX6")]
pub type Dtx6 = crate::Reg<dtx6::Dtx6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx6;
#[doc = "DTX7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx7`]
module"]
#[doc(alias = "DTX7")]
pub type Dtx7 = crate::Reg<dtx7::Dtx7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx7;
#[doc = "DTX8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx8`]
module"]
#[doc(alias = "DTX8")]
pub type Dtx8 = crate::Reg<dtx8::Dtx8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx8;
#[doc = "DTX9 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx9::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx9::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx9`]
module"]
#[doc(alias = "DTX9")]
pub type Dtx9 = crate::Reg<dtx9::Dtx9Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx9;
#[doc = "DTX10 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx10::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx10::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx10`]
module"]
#[doc(alias = "DTX10")]
pub type Dtx10 = crate::Reg<dtx10::Dtx10Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx10;
#[doc = "DTX11 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx11::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx11::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx11`]
module"]
#[doc(alias = "DTX11")]
pub type Dtx11 = crate::Reg<dtx11::Dtx11Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx11;
#[doc = "PLLM0L (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm0l::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm0l::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllm0l`]
module"]
#[doc(alias = "PLLM0L")]
pub type Pllm0l = crate::Reg<pllm0l::Pllm0lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllm0l;
#[doc = "PLLM0H (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm0h::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm0h::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllm0h`]
module"]
#[doc(alias = "PLLM0H")]
pub type Pllm0h = crate::Reg<pllm0h::Pllm0hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllm0h;
#[doc = "PLLM1L (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm1l::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm1l::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllm1l`]
module"]
#[doc(alias = "PLLM1L")]
pub type Pllm1l = crate::Reg<pllm1l::Pllm1lSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllm1l;
#[doc = "PLLM1H (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm1h::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm1h::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllm1h`]
module"]
#[doc(alias = "PLLM1H")]
pub type Pllm1h = crate::Reg<pllm1h::Pllm1hSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllm1h;
#[doc = "CALMCRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`calmcrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`calmcrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@calmcrs`]
module"]
#[doc(alias = "CALMCRS")]
pub type Calmcrs = crate::Reg<calmcrs::CalmcrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod calmcrs;
#[doc = "CALMMID (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`calmmid::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`calmmid::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@calmmid`]
module"]
#[doc(alias = "CALMMID")]
pub type Calmmid = crate::Reg<calmmid::CalmmidSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod calmmid;
#[doc = "REFDIV (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`refdiv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`refdiv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@refdiv`]
module"]
#[doc(alias = "REFDIV")]
pub type Refdiv = crate::Reg<refdiv::RefdivSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod refdiv;
#[doc = "DLOCTL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloctl0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dloctl0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dloctl0`]
module"]
#[doc(alias = "DLOCTL0")]
pub type Dloctl0 = crate::Reg<dloctl0::Dloctl0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dloctl0;
#[doc = "DLOCTL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloctl1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dloctl1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dloctl1`]
module"]
#[doc(alias = "DLOCTL1")]
pub type Dloctl1 = crate::Reg<dloctl1::Dloctl1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dloctl1;
#[doc = "DCOOVR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoovr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoovr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcoovr0`]
module"]
#[doc(alias = "DCOOVR0")]
pub type Dcoovr0 = crate::Reg<dcoovr0::Dcoovr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dcoovr0;
#[doc = "DCOOVR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoovr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoovr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcoovr1`]
module"]
#[doc(alias = "DCOOVR1")]
pub type Dcoovr1 = crate::Reg<dcoovr1::Dcoovr1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dcoovr1;
#[doc = "DTST (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtst::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtst::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtst`]
module"]
#[doc(alias = "DTST")]
pub type Dtst = crate::Reg<dtst::DtstSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtst;
#[doc = "DLOEV (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloev::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dloev`]
module"]
#[doc(alias = "DLOEV")]
pub type Dloev = crate::Reg<dloev::DloevSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dloev;
#[doc = "DTSTRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtstrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtstrd`]
module"]
#[doc(alias = "DTSTRD")]
pub type Dtstrd = crate::Reg<dtstrd::DtstrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtstrd;
#[doc = "FDCOSPANLSB (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdcospanlsb::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fdcospanlsb`]
module"]
#[doc(alias = "FDCOSPANLSB")]
pub type Fdcospanlsb = crate::Reg<fdcospanlsb::FdcospanlsbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fdcospanlsb;
#[doc = "FDCOSPANMSB (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdcospanmsb::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fdcospanmsb`]
module"]
#[doc(alias = "FDCOSPANMSB")]
pub type Fdcospanmsb = crate::Reg<fdcospanmsb::FdcospanmsbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fdcospanmsb;
#[doc = "TDCCAL (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdccal::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdccal`]
module"]
#[doc(alias = "TDCCAL")]
pub type Tdccal = crate::Reg<tdccal::TdccalSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdccal;
#[doc = "TDCCALLOW (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdccallow::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdccallow`]
module"]
#[doc(alias = "TDCCALLOW")]
pub type Tdccallow = crate::Reg<tdccallow::TdccallowSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdccallow;
#[doc = "TDCCALHIGH (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdccalhigh::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdccalhigh`]
module"]
#[doc(alias = "TDCCALHIGH")]
pub type Tdccalhigh = crate::Reg<tdccalhigh::TdccalhighSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdccalhigh;
#[doc = "TDCODET (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcodet::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdcodet`]
module"]
#[doc(alias = "TDCODET")]
pub type Tdcodet = crate::Reg<tdcodet::TdcodetSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdcodet;
#[doc = "CALRES (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`calres::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@calres`]
module"]
#[doc(alias = "CALRES")]
pub type Calres = crate::Reg<calres::CalresSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod calres;
#[doc = "GPI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpi`]
module"]
#[doc(alias = "GPI")]
pub type Gpi = crate::Reg<gpi::GpiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpi;
#[doc = "MATHACCELIN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mathaccelin::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mathaccelin::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mathaccelin`]
module"]
#[doc(alias = "MATHACCELIN")]
pub type Mathaccelin = crate::Reg<mathaccelin::MathaccelinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mathaccelin;
#[doc = "LIN2LOGOUT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lin2logout::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lin2logout`]
module"]
#[doc(alias = "LIN2LOGOUT")]
pub type Lin2logout = crate::Reg<lin2logout::Lin2logoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lin2logout;
#[doc = "DIVBY3OUT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divby3out::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divby3out`]
module"]
#[doc(alias = "DIVBY3OUT")]
pub type Divby3out = crate::Reg<divby3out::Divby3outSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divby3out;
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
#[doc = "TRCCTRL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcctrl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcctrl`]
module"]
#[doc(alias = "TRCCTRL")]
pub type Trcctrl = crate::Reg<trcctrl::TrcctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcctrl;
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
#[doc = "GPOCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctl`]
module"]
#[doc(alias = "GPOCTL")]
pub type Gpoctl = crate::Reg<gpoctl::GpoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctl;
#[doc = "ANAISOCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`anaisoctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`anaisoctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@anaisoctl`]
module"]
#[doc(alias = "ANAISOCTL")]
pub type Anaisoctl = crate::Reg<anaisoctl::AnaisoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod anaisoctl;
#[doc = "DIVCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divctl`]
module"]
#[doc(alias = "DIVCTL")]
pub type Divctl = crate::Reg<divctl::DivctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divctl;
#[doc = "RXCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxctrl`]
module"]
#[doc(alias = "RXCTRL")]
pub type Rxctrl = crate::Reg<rxctrl::RxctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxctrl;
#[doc = "MAGNACC0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnacc0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnacc0`]
module"]
#[doc(alias = "MAGNACC0")]
pub type Magnacc0 = crate::Reg<magnacc0::Magnacc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnacc0;
#[doc = "MAGNACC1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnacc1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnacc1`]
module"]
#[doc(alias = "MAGNACC1")]
pub type Magnacc1 = crate::Reg<magnacc1::Magnacc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnacc1;
#[doc = "RSSI (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssi::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rssi::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rssi`]
module"]
#[doc(alias = "RSSI")]
pub type Rssi = crate::Reg<rssi::RssiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rssi;
#[doc = "RSSIMAX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssimax::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rssimax::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rssimax`]
module"]
#[doc(alias = "RSSIMAX")]
pub type Rssimax = crate::Reg<rssimax::RssimaxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rssimax;
#[doc = "RFGAIN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfgain::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfgain::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfgain`]
module"]
#[doc(alias = "RFGAIN")]
pub type Rfgain = crate::Reg<rfgain::RfgainSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfgain;
#[doc = "IFADCSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadcstat`]
module"]
#[doc(alias = "IFADCSTAT")]
pub type Ifadcstat = crate::Reg<ifadcstat::IfadcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadcstat;
#[doc = "DIVSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divsta`]
module"]
#[doc(alias = "DIVSTA")]
pub type Divsta = crate::Reg<divsta::DivstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divsta;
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
#[doc = "PRODUCTL (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`productl::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@productl`]
module"]
#[doc(alias = "PRODUCTL")]
pub type Productl = crate::Reg<productl::ProductlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod productl;
#[doc = "PRODUCTH (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`producth::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@producth`]
module"]
#[doc(alias = "PRODUCTH")]
pub type Producth = crate::Reg<producth::ProducthSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod producth;
#[doc = "MULTSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`multsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@multsta`]
module"]
#[doc(alias = "MULTSTA")]
pub type Multsta = crate::Reg<multsta::MultstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod multsta;
#[doc = "MULTCFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`multcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`multcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@multcfg`]
module"]
#[doc(alias = "MULTCFG")]
pub type Multcfg = crate::Reg<multcfg::MultcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod multcfg;
#[doc = "PA1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa1`]
module"]
#[doc(alias = "PA1")]
pub type Pa1 = crate::Reg<pa1::Pa1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pa1;
#[doc = "PA2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa2`]
module"]
#[doc(alias = "PA2")]
pub type Pa2 = crate::Reg<pa2::Pa2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pa2;
