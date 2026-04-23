#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    fwsrc_enable: FwsrcEnable,
    pdreq_init: PdreqInit,
    evt1_evt0: Evt1Evt0,
    evtmsk1_evtmsk0: Evtmsk1Evtmsk0,
    evtclr1_evtclr0: Evtclr1Evtclr0,
    hfxtstat: Hfxtstat,
    rfstate: Rfstate,
    spin: Spin,
    _reserved8: [u8; 0x04],
    cmdpar0_api: Cmdpar0Api,
    msgbox_cmdpar1: MsgboxCmdpar1,
    mcedatin0_mcedatout0: Mcedatin0Mcedatout0,
    mcecmdin_mcecmdout: McecmdinMcecmdout,
    pbedatout0_pbedatout1: Pbedatout0Pbedatout1,
    pbecmdout_pbedatin0: PbecmdoutPbedatin0,
    strb_pbecmdin: StrbPbecmdin,
    magnthrcfg: Magnthrcfg,
    rssioffset_magnthr: RssioffsetMagnthr,
    magnctl0_gainctl: Magnctl0Gainctl,
    spare0_magnctl1: Spare0Magnctl1,
    spare2_spare1: Spare2Spare1,
    spare4_spare3: Spare4Spare3,
    lna_spare5: LnaSpare5,
    pa0_ifamprfldo: Pa0Ifamprfldo,
    ifadc0_ulna: Ifadc0Ulna,
    ifadclf_ifadc1: IfadclfIfadc1,
    ifadcaldo_ifadcquant: IfadcaldoIfadcquant,
    ifadctst_ifadcdldo: IfadctstIfadcdldo,
    atstref: Atstref,
    div_dco: DivDco,
    tdcldo_divldo: TdcldoDivldo,
    dcoldo1_dcoldo0: Dcoldo1Dcoldo0,
    pre1_pre0: Pre1Pre0,
    pre3_pre2: Pre3Pre2,
    cal1_cal0: Cal1Cal0,
    cal3_cal2: Cal3Cal2,
    misc1_misc0: Misc1Misc0,
    lf1_lf0: Lf1Lf0,
    phinit_phedisc: PhinitPhedisc,
    pllmon1_pllmon0: Pllmon1Pllmon0,
    mod1_mod0: Mod1Mod0,
    dtx1_dtx0: Dtx1Dtx0,
    dtx3_dtx2: Dtx3Dtx2,
    dtx5_dtx4: Dtx5Dtx4,
    dtx7_dtx6: Dtx7Dtx6,
    dtx9_dtx8: Dtx9Dtx8,
    dtx11_dtx10: Dtx11Dtx10,
    pllm0: Pllm0,
    pllm1: Pllm1,
    calmmid_calmcrs: CalmmidCalmcrs,
    refdiv: Refdiv,
    dloctl0: Dloctl0,
    dloctl1: Dloctl1,
    dcoovr1_dcoovr0: Dcoovr1Dcoovr0,
    dloev_dtst: DloevDtst,
    dtstrd: Dtstrd,
    fdcospanmsb_fdcospanlsb: FdcospanmsbFdcospanlsb,
    tdccallow_tdccal: TdccallowTdccal,
    tdcodet_tdccalhigh: TdcodetTdccalhigh,
    gpi_calres: GpiCalres,
    lin2logout_mathaccelin: Lin2logoutMathaccelin,
    timctl_divby3out: TimctlDivby3out,
    timper_timinc: TimperTiminc,
    timcapt_timcnt: TimcaptTimcnt,
    trcstat_trcctrl: TrcstatTrcctrl,
    trcpar0_trccmd: Trcpar0Trccmd,
    gpoctl_trcpar1: GpoctlTrcpar1,
    divctl_anaisoctl: DivctlAnaisoctl,
    magnacc0_rxctrl: Magnacc0Rxctrl,
    rssi_magnacc1: RssiMagnacc1,
    rfgain_rssimax: RfgainRssimax,
    divsta_ifadcstat: DivstaIfadcstat,
    dividend: Dividend,
    divisor: Divisor,
    quotient: Quotient,
    product: Product,
    multsta: Multsta,
    pa1_multcfg: Pa1Multcfg,
    pa2: Pa2,
}
impl RegisterBlock {
    #[doc = "0x00 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fwsrc_enable(&self) -> &FwsrcEnable {
        &self.fwsrc_enable
    }
    #[doc = "0x04 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pdreq_init(&self) -> &PdreqInit {
        &self.pdreq_init
    }
    #[doc = "0x08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt1_evt0(&self) -> &Evt1Evt0 {
        &self.evt1_evt0
    }
    #[doc = "0x0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk1_evtmsk0(&self) -> &Evtmsk1Evtmsk0 {
        &self.evtmsk1_evtmsk0
    }
    #[doc = "0x10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr1_evtclr0(&self) -> &Evtclr1Evtclr0 {
        &self.evtclr1_evtclr0
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn hfxtstat(&self) -> &Hfxtstat {
        &self.hfxtstat
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfstate(&self) -> &Rfstate {
        &self.rfstate
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spin(&self) -> &Spin {
        &self.spin
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar0_api(&self) -> &Cmdpar0Api {
        &self.cmdpar0_api
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn msgbox_cmdpar1(&self) -> &MsgboxCmdpar1 {
        &self.msgbox_cmdpar1
    }
    #[doc = "0x2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatin0_mcedatout0(&self) -> &Mcedatin0Mcedatout0 {
        &self.mcedatin0_mcedatout0
    }
    #[doc = "0x30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcecmdin_mcecmdout(&self) -> &McecmdinMcecmdout {
        &self.mcecmdin_mcecmdout
    }
    #[doc = "0x34 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatout0_pbedatout1(&self) -> &Pbedatout0Pbedatout1 {
        &self.pbedatout0_pbedatout1
    }
    #[doc = "0x38 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbecmdout_pbedatin0(&self) -> &PbecmdoutPbedatin0 {
        &self.pbecmdout_pbedatin0
    }
    #[doc = "0x3c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb_pbecmdin(&self) -> &StrbPbecmdin {
        &self.strb_pbecmdin
    }
    #[doc = "0x40 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnthrcfg(&self) -> &Magnthrcfg {
        &self.magnthrcfg
    }
    #[doc = "0x44 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rssioffset_magnthr(&self) -> &RssioffsetMagnthr {
        &self.rssioffset_magnthr
    }
    #[doc = "0x48 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnctl0_gainctl(&self) -> &Magnctl0Gainctl {
        &self.magnctl0_gainctl
    }
    #[doc = "0x4c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare0_magnctl1(&self) -> &Spare0Magnctl1 {
        &self.spare0_magnctl1
    }
    #[doc = "0x50 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare2_spare1(&self) -> &Spare2Spare1 {
        &self.spare2_spare1
    }
    #[doc = "0x54 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare4_spare3(&self) -> &Spare4Spare3 {
        &self.spare4_spare3
    }
    #[doc = "0x58 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lna_spare5(&self) -> &LnaSpare5 {
        &self.lna_spare5
    }
    #[doc = "0x5c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pa0_ifamprfldo(&self) -> &Pa0Ifamprfldo {
        &self.pa0_ifamprfldo
    }
    #[doc = "0x60 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadc0_ulna(&self) -> &Ifadc0Ulna {
        &self.ifadc0_ulna
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadclf_ifadc1(&self) -> &IfadclfIfadc1 {
        &self.ifadclf_ifadc1
    }
    #[doc = "0x68 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadcaldo_ifadcquant(&self) -> &IfadcaldoIfadcquant {
        &self.ifadcaldo_ifadcquant
    }
    #[doc = "0x6c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ifadctst_ifadcdldo(&self) -> &IfadctstIfadcdldo {
        &self.ifadctst_ifadcdldo
    }
    #[doc = "0x70 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn atstref(&self) -> &Atstref {
        &self.atstref
    }
    #[doc = "0x74 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn div_dco(&self) -> &DivDco {
        &self.div_dco
    }
    #[doc = "0x78 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdcldo_divldo(&self) -> &TdcldoDivldo {
        &self.tdcldo_divldo
    }
    #[doc = "0x7c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dcoldo1_dcoldo0(&self) -> &Dcoldo1Dcoldo0 {
        &self.dcoldo1_dcoldo0
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pre1_pre0(&self) -> &Pre1Pre0 {
        &self.pre1_pre0
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pre3_pre2(&self) -> &Pre3Pre2 {
        &self.pre3_pre2
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cal1_cal0(&self) -> &Cal1Cal0 {
        &self.cal1_cal0
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cal3_cal2(&self) -> &Cal3Cal2 {
        &self.cal3_cal2
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn misc1_misc0(&self) -> &Misc1Misc0 {
        &self.misc1_misc0
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lf1_lf0(&self) -> &Lf1Lf0 {
        &self.lf1_lf0
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phinit_phedisc(&self) -> &PhinitPhedisc {
        &self.phinit_phedisc
    }
    #[doc = "0x9c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllmon1_pllmon0(&self) -> &Pllmon1Pllmon0 {
        &self.pllmon1_pllmon0
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mod1_mod0(&self) -> &Mod1Mod0 {
        &self.mod1_mod0
    }
    #[doc = "0xa4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx1_dtx0(&self) -> &Dtx1Dtx0 {
        &self.dtx1_dtx0
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx3_dtx2(&self) -> &Dtx3Dtx2 {
        &self.dtx3_dtx2
    }
    #[doc = "0xac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx5_dtx4(&self) -> &Dtx5Dtx4 {
        &self.dtx5_dtx4
    }
    #[doc = "0xb0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx7_dtx6(&self) -> &Dtx7Dtx6 {
        &self.dtx7_dtx6
    }
    #[doc = "0xb4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx9_dtx8(&self) -> &Dtx9Dtx8 {
        &self.dtx9_dtx8
    }
    #[doc = "0xb8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtx11_dtx10(&self) -> &Dtx11Dtx10 {
        &self.dtx11_dtx10
    }
    #[doc = "0xbc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllm0(&self) -> &Pllm0 {
        &self.pllm0
    }
    #[doc = "0xc0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pllm1(&self) -> &Pllm1 {
        &self.pllm1
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn calmmid_calmcrs(&self) -> &CalmmidCalmcrs {
        &self.calmmid_calmcrs
    }
    #[doc = "0xc8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn refdiv(&self) -> &Refdiv {
        &self.refdiv
    }
    #[doc = "0xcc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dloctl0(&self) -> &Dloctl0 {
        &self.dloctl0
    }
    #[doc = "0xd0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dloctl1(&self) -> &Dloctl1 {
        &self.dloctl1
    }
    #[doc = "0xd4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dcoovr1_dcoovr0(&self) -> &Dcoovr1Dcoovr0 {
        &self.dcoovr1_dcoovr0
    }
    #[doc = "0xd8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dloev_dtst(&self) -> &DloevDtst {
        &self.dloev_dtst
    }
    #[doc = "0xdc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dtstrd(&self) -> &Dtstrd {
        &self.dtstrd
    }
    #[doc = "0xe0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fdcospanmsb_fdcospanlsb(&self) -> &FdcospanmsbFdcospanlsb {
        &self.fdcospanmsb_fdcospanlsb
    }
    #[doc = "0xe4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdccallow_tdccal(&self) -> &TdccallowTdccal {
        &self.tdccallow_tdccal
    }
    #[doc = "0xe8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tdcodet_tdccalhigh(&self) -> &TdcodetTdccalhigh {
        &self.tdcodet_tdccalhigh
    }
    #[doc = "0xec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpi_calres(&self) -> &GpiCalres {
        &self.gpi_calres
    }
    #[doc = "0xf0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lin2logout_mathaccelin(&self) -> &Lin2logoutMathaccelin {
        &self.lin2logout_mathaccelin
    }
    #[doc = "0xf4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl_divby3out(&self) -> &TimctlDivby3out {
        &self.timctl_divby3out
    }
    #[doc = "0xf8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper_timinc(&self) -> &TimperTiminc {
        &self.timper_timinc
    }
    #[doc = "0xfc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt_timcnt(&self) -> &TimcaptTimcnt {
        &self.timcapt_timcnt
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcstat_trcctrl(&self) -> &TrcstatTrcctrl {
        &self.trcstat_trcctrl
    }
    #[doc = "0x104 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar0_trccmd(&self) -> &Trcpar0Trccmd {
        &self.trcpar0_trccmd
    }
    #[doc = "0x108 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctl_trcpar1(&self) -> &GpoctlTrcpar1 {
        &self.gpoctl_trcpar1
    }
    #[doc = "0x10c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divctl_anaisoctl(&self) -> &DivctlAnaisoctl {
        &self.divctl_anaisoctl
    }
    #[doc = "0x110 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn magnacc0_rxctrl(&self) -> &Magnacc0Rxctrl {
        &self.magnacc0_rxctrl
    }
    #[doc = "0x114 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rssi_magnacc1(&self) -> &RssiMagnacc1 {
        &self.rssi_magnacc1
    }
    #[doc = "0x118 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfgain_rssimax(&self) -> &RfgainRssimax {
        &self.rfgain_rssimax
    }
    #[doc = "0x11c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divsta_ifadcstat(&self) -> &DivstaIfadcstat {
        &self.divsta_ifadcstat
    }
    #[doc = "0x120 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dividend(&self) -> &Dividend {
        &self.dividend
    }
    #[doc = "0x124 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn divisor(&self) -> &Divisor {
        &self.divisor
    }
    #[doc = "0x128 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn quotient(&self) -> &Quotient {
        &self.quotient
    }
    #[doc = "0x12c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn product(&self) -> &Product {
        &self.product
    }
    #[doc = "0x130 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn multsta(&self) -> &Multsta {
        &self.multsta
    }
    #[doc = "0x134 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pa1_multcfg(&self) -> &Pa1Multcfg {
        &self.pa1_multcfg
    }
    #[doc = "0x138 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pa2(&self) -> &Pa2 {
        &self.pa2
    }
}
#[doc = "FWSRC_ENABLE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc_enable::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc_enable::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fwsrc_enable`]
module"]
#[doc(alias = "FWSRC_ENABLE")]
pub type FwsrcEnable = crate::Reg<fwsrc_enable::FwsrcEnableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fwsrc_enable;
#[doc = "PDREQ_INIT (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq_init::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdreq_init`]
module"]
#[doc(alias = "PDREQ_INIT")]
pub type PdreqInit = crate::Reg<pdreq_init::PdreqInitSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pdreq_init;
#[doc = "EVT1_EVT0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt1_evt0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt1_evt0`]
module"]
#[doc(alias = "EVT1_EVT0")]
pub type Evt1Evt0 = crate::Reg<evt1_evt0::Evt1Evt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt1_evt0;
#[doc = "EVTMSK1_EVTMSK0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk1_evtmsk0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk1_evtmsk0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk1_evtmsk0`]
module"]
#[doc(alias = "EVTMSK1_EVTMSK0")]
pub type Evtmsk1Evtmsk0 = crate::Reg<evtmsk1_evtmsk0::Evtmsk1Evtmsk0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk1_evtmsk0;
#[doc = "EVTCLR1_EVTCLR0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr1_evtclr0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr1_evtclr0`]
module"]
#[doc(alias = "EVTCLR1_EVTCLR0")]
pub type Evtclr1Evtclr0 = crate::Reg<evtclr1_evtclr0::Evtclr1Evtclr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr1_evtclr0;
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
#[doc = "CMDPAR0_API (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar0_api::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar0_api`]
module"]
#[doc(alias = "CMDPAR0_API")]
pub type Cmdpar0Api = crate::Reg<cmdpar0_api::Cmdpar0ApiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar0_api;
#[doc = "MSGBOX_CMDPAR1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox_cmdpar1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@msgbox_cmdpar1`]
module"]
#[doc(alias = "MSGBOX_CMDPAR1")]
pub type MsgboxCmdpar1 = crate::Reg<msgbox_cmdpar1::MsgboxCmdpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod msgbox_cmdpar1;
#[doc = "MCEDATIN0_MCEDATOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatin0_mcedatout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcedatin0_mcedatout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcedatin0_mcedatout0`]
module"]
#[doc(alias = "MCEDATIN0_MCEDATOUT0")]
pub type Mcedatin0Mcedatout0 = crate::Reg<mcedatin0_mcedatout0::Mcedatin0Mcedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcedatin0_mcedatout0;
#[doc = "MCECMDIN_MCECMDOUT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcecmdin_mcecmdout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcecmdin_mcecmdout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcecmdin_mcecmdout`]
module"]
#[doc(alias = "MCECMDIN_MCECMDOUT")]
pub type McecmdinMcecmdout = crate::Reg<mcecmdin_mcecmdout::McecmdinMcecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcecmdin_mcecmdout;
#[doc = "PBEDATOUT0_PBEDATOUT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatout0_pbedatout1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatout0_pbedatout1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbedatout0_pbedatout1`]
module"]
#[doc(alias = "PBEDATOUT0_PBEDATOUT1")]
pub type Pbedatout0Pbedatout1 = crate::Reg<pbedatout0_pbedatout1::Pbedatout0Pbedatout1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbedatout0_pbedatout1;
#[doc = "PBECMDOUT_PBEDATIN0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbecmdout_pbedatin0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbecmdout_pbedatin0`]
module"]
#[doc(alias = "PBECMDOUT_PBEDATIN0")]
pub type PbecmdoutPbedatin0 = crate::Reg<pbecmdout_pbedatin0::PbecmdoutPbedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbecmdout_pbedatin0;
#[doc = "STRB_PBECMDIN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`strb_pbecmdin::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb_pbecmdin::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strb_pbecmdin`]
module"]
#[doc(alias = "STRB_PBECMDIN")]
pub type StrbPbecmdin = crate::Reg<strb_pbecmdin::StrbPbecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strb_pbecmdin;
#[doc = "MAGNTHRCFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnthrcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnthrcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnthrcfg`]
module"]
#[doc(alias = "MAGNTHRCFG")]
pub type Magnthrcfg = crate::Reg<magnthrcfg::MagnthrcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnthrcfg;
#[doc = "RSSIOFFSET_MAGNTHR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssioffset_magnthr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rssioffset_magnthr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rssioffset_magnthr`]
module"]
#[doc(alias = "RSSIOFFSET_MAGNTHR")]
pub type RssioffsetMagnthr = crate::Reg<rssioffset_magnthr::RssioffsetMagnthrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rssioffset_magnthr;
#[doc = "MAGNCTL0_GAINCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnctl0_gainctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnctl0_gainctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnctl0_gainctl`]
module"]
#[doc(alias = "MAGNCTL0_GAINCTL")]
pub type Magnctl0Gainctl = crate::Reg<magnctl0_gainctl::Magnctl0GainctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnctl0_gainctl;
#[doc = "SPARE0_MAGNCTL1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare0_magnctl1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare0_magnctl1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare0_magnctl1`]
module"]
#[doc(alias = "SPARE0_MAGNCTL1")]
pub type Spare0Magnctl1 = crate::Reg<spare0_magnctl1::Spare0Magnctl1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare0_magnctl1;
#[doc = "SPARE2_SPARE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare2_spare1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare2_spare1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare2_spare1`]
module"]
#[doc(alias = "SPARE2_SPARE1")]
pub type Spare2Spare1 = crate::Reg<spare2_spare1::Spare2Spare1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare2_spare1;
#[doc = "SPARE4_SPARE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare4_spare3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare4_spare3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare4_spare3`]
module"]
#[doc(alias = "SPARE4_SPARE3")]
pub type Spare4Spare3 = crate::Reg<spare4_spare3::Spare4Spare3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare4_spare3;
#[doc = "LNA_SPARE5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lna_spare5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lna_spare5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lna_spare5`]
module"]
#[doc(alias = "LNA_SPARE5")]
pub type LnaSpare5 = crate::Reg<lna_spare5::LnaSpare5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lna_spare5;
#[doc = "PA0_IFAMPRFLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa0_ifamprfldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa0_ifamprfldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa0_ifamprfldo`]
module"]
#[doc(alias = "PA0_IFAMPRFLDO")]
pub type Pa0Ifamprfldo = crate::Reg<pa0_ifamprfldo::Pa0IfamprfldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pa0_ifamprfldo;
#[doc = "IFADC0_ULNA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadc0_ulna::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadc0_ulna::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadc0_ulna`]
module"]
#[doc(alias = "IFADC0_ULNA")]
pub type Ifadc0Ulna = crate::Reg<ifadc0_ulna::Ifadc0UlnaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadc0_ulna;
#[doc = "IFADCLF_IFADC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadclf_ifadc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadclf_ifadc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadclf_ifadc1`]
module"]
#[doc(alias = "IFADCLF_IFADC1")]
pub type IfadclfIfadc1 = crate::Reg<ifadclf_ifadc1::IfadclfIfadc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadclf_ifadc1;
#[doc = "IFADCALDO_IFADCQUANT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcaldo_ifadcquant::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcaldo_ifadcquant::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadcaldo_ifadcquant`]
module"]
#[doc(alias = "IFADCALDO_IFADCQUANT")]
pub type IfadcaldoIfadcquant = crate::Reg<ifadcaldo_ifadcquant::IfadcaldoIfadcquantSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadcaldo_ifadcquant;
#[doc = "IFADCTST_IFADCDLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadctst_ifadcdldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadctst_ifadcdldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ifadctst_ifadcdldo`]
module"]
#[doc(alias = "IFADCTST_IFADCDLDO")]
pub type IfadctstIfadcdldo = crate::Reg<ifadctst_ifadcdldo::IfadctstIfadcdldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ifadctst_ifadcdldo;
#[doc = "ATSTREF (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atstref::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atstref::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@atstref`]
module"]
#[doc(alias = "ATSTREF")]
pub type Atstref = crate::Reg<atstref::AtstrefSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod atstref;
#[doc = "DIV_DCO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`div_dco::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`div_dco::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@div_dco`]
module"]
#[doc(alias = "DIV_DCO")]
pub type DivDco = crate::Reg<div_dco::DivDcoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod div_dco;
#[doc = "TDCLDO_DIVLDO (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcldo_divldo::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcldo_divldo::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdcldo_divldo`]
module"]
#[doc(alias = "TDCLDO_DIVLDO")]
pub type TdcldoDivldo = crate::Reg<tdcldo_divldo::TdcldoDivldoSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdcldo_divldo;
#[doc = "DCOLDO1_DCOLDO0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoldo1_dcoldo0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoldo1_dcoldo0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcoldo1_dcoldo0`]
module"]
#[doc(alias = "DCOLDO1_DCOLDO0")]
pub type Dcoldo1Dcoldo0 = crate::Reg<dcoldo1_dcoldo0::Dcoldo1Dcoldo0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dcoldo1_dcoldo0;
#[doc = "PRE1_PRE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre1_pre0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre1_pre0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pre1_pre0`]
module"]
#[doc(alias = "PRE1_PRE0")]
pub type Pre1Pre0 = crate::Reg<pre1_pre0::Pre1Pre0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pre1_pre0;
#[doc = "PRE3_PRE2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre3_pre2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre3_pre2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pre3_pre2`]
module"]
#[doc(alias = "PRE3_PRE2")]
pub type Pre3Pre2 = crate::Reg<pre3_pre2::Pre3Pre2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pre3_pre2;
#[doc = "CAL1_CAL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal1_cal0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal1_cal0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cal1_cal0`]
module"]
#[doc(alias = "CAL1_CAL0")]
pub type Cal1Cal0 = crate::Reg<cal1_cal0::Cal1Cal0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cal1_cal0;
#[doc = "CAL3_CAL2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal3_cal2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal3_cal2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cal3_cal2`]
module"]
#[doc(alias = "CAL3_CAL2")]
pub type Cal3Cal2 = crate::Reg<cal3_cal2::Cal3Cal2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cal3_cal2;
#[doc = "MISC1_MISC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`misc1_misc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`misc1_misc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@misc1_misc0`]
module"]
#[doc(alias = "MISC1_MISC0")]
pub type Misc1Misc0 = crate::Reg<misc1_misc0::Misc1Misc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod misc1_misc0;
#[doc = "LF1_LF0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lf1_lf0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lf1_lf0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lf1_lf0`]
module"]
#[doc(alias = "LF1_LF0")]
pub type Lf1Lf0 = crate::Reg<lf1_lf0::Lf1Lf0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lf1_lf0;
#[doc = "PHINIT_PHEDISC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phinit_phedisc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phinit_phedisc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phinit_phedisc`]
module"]
#[doc(alias = "PHINIT_PHEDISC")]
pub type PhinitPhedisc = crate::Reg<phinit_phedisc::PhinitPhediscSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phinit_phedisc;
#[doc = "PLLMON1_PLLMON0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllmon1_pllmon0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllmon1_pllmon0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllmon1_pllmon0`]
module"]
#[doc(alias = "PLLMON1_PLLMON0")]
pub type Pllmon1Pllmon0 = crate::Reg<pllmon1_pllmon0::Pllmon1Pllmon0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllmon1_pllmon0;
#[doc = "MOD1_MOD0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mod1_mod0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mod1_mod0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mod1_mod0`]
module"]
#[doc(alias = "MOD1_MOD0")]
pub type Mod1Mod0 = crate::Reg<mod1_mod0::Mod1Mod0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mod1_mod0;
#[doc = "DTX1_DTX0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx1_dtx0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx1_dtx0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx1_dtx0`]
module"]
#[doc(alias = "DTX1_DTX0")]
pub type Dtx1Dtx0 = crate::Reg<dtx1_dtx0::Dtx1Dtx0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx1_dtx0;
#[doc = "DTX3_DTX2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx3_dtx2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx3_dtx2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx3_dtx2`]
module"]
#[doc(alias = "DTX3_DTX2")]
pub type Dtx3Dtx2 = crate::Reg<dtx3_dtx2::Dtx3Dtx2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx3_dtx2;
#[doc = "DTX5_DTX4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx5_dtx4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx5_dtx4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx5_dtx4`]
module"]
#[doc(alias = "DTX5_DTX4")]
pub type Dtx5Dtx4 = crate::Reg<dtx5_dtx4::Dtx5Dtx4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx5_dtx4;
#[doc = "DTX7_DTX6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx7_dtx6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx7_dtx6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx7_dtx6`]
module"]
#[doc(alias = "DTX7_DTX6")]
pub type Dtx7Dtx6 = crate::Reg<dtx7_dtx6::Dtx7Dtx6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx7_dtx6;
#[doc = "DTX9_DTX8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx9_dtx8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx9_dtx8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx9_dtx8`]
module"]
#[doc(alias = "DTX9_DTX8")]
pub type Dtx9Dtx8 = crate::Reg<dtx9_dtx8::Dtx9Dtx8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx9_dtx8;
#[doc = "DTX11_DTX10 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx11_dtx10::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx11_dtx10::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtx11_dtx10`]
module"]
#[doc(alias = "DTX11_DTX10")]
pub type Dtx11Dtx10 = crate::Reg<dtx11_dtx10::Dtx11Dtx10Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtx11_dtx10;
#[doc = "PLLM0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllm0`]
module"]
#[doc(alias = "PLLM0")]
pub type Pllm0 = crate::Reg<pllm0::Pllm0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllm0;
#[doc = "PLLM1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pllm1`]
module"]
#[doc(alias = "PLLM1")]
pub type Pllm1 = crate::Reg<pllm1::Pllm1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pllm1;
#[doc = "CALMMID_CALMCRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`calmmid_calmcrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`calmmid_calmcrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@calmmid_calmcrs`]
module"]
#[doc(alias = "CALMMID_CALMCRS")]
pub type CalmmidCalmcrs = crate::Reg<calmmid_calmcrs::CalmmidCalmcrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod calmmid_calmcrs;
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
#[doc = "DCOOVR1_DCOOVR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoovr1_dcoovr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoovr1_dcoovr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcoovr1_dcoovr0`]
module"]
#[doc(alias = "DCOOVR1_DCOOVR0")]
pub type Dcoovr1Dcoovr0 = crate::Reg<dcoovr1_dcoovr0::Dcoovr1Dcoovr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dcoovr1_dcoovr0;
#[doc = "DLOEV_DTST (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloev_dtst::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dloev_dtst::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dloev_dtst`]
module"]
#[doc(alias = "DLOEV_DTST")]
pub type DloevDtst = crate::Reg<dloev_dtst::DloevDtstSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dloev_dtst;
#[doc = "DTSTRD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtstrd::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtstrd`]
module"]
#[doc(alias = "DTSTRD")]
pub type Dtstrd = crate::Reg<dtstrd::DtstrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dtstrd;
#[doc = "FDCOSPANMSB_FDCOSPANLSB (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdcospanmsb_fdcospanlsb::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fdcospanmsb_fdcospanlsb`]
module"]
#[doc(alias = "FDCOSPANMSB_FDCOSPANLSB")]
pub type FdcospanmsbFdcospanlsb = crate::Reg<fdcospanmsb_fdcospanlsb::FdcospanmsbFdcospanlsbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fdcospanmsb_fdcospanlsb;
#[doc = "TDCCALLOW_TDCCAL (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdccallow_tdccal::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdccallow_tdccal`]
module"]
#[doc(alias = "TDCCALLOW_TDCCAL")]
pub type TdccallowTdccal = crate::Reg<tdccallow_tdccal::TdccallowTdccalSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdccallow_tdccal;
#[doc = "TDCODET_TDCCALHIGH (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcodet_tdccalhigh::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tdcodet_tdccalhigh`]
module"]
#[doc(alias = "TDCODET_TDCCALHIGH")]
pub type TdcodetTdccalhigh = crate::Reg<tdcodet_tdccalhigh::TdcodetTdccalhighSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tdcodet_tdccalhigh;
#[doc = "GPI_CALRES (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpi_calres::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpi_calres`]
module"]
#[doc(alias = "GPI_CALRES")]
pub type GpiCalres = crate::Reg<gpi_calres::GpiCalresSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpi_calres;
#[doc = "LIN2LOGOUT_MATHACCELIN (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lin2logout_mathaccelin::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lin2logout_mathaccelin::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lin2logout_mathaccelin`]
module"]
#[doc(alias = "LIN2LOGOUT_MATHACCELIN")]
pub type Lin2logoutMathaccelin = crate::Reg<lin2logout_mathaccelin::Lin2logoutMathaccelinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lin2logout_mathaccelin;
#[doc = "TIMCTL_DIVBY3OUT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl_divby3out::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timctl_divby3out`]
module"]
#[doc(alias = "TIMCTL_DIVBY3OUT")]
pub type TimctlDivby3out = crate::Reg<timctl_divby3out::TimctlDivby3outSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timctl_divby3out;
#[doc = "TIMPER_TIMINC (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timper_timinc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timper_timinc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timper_timinc`]
module"]
#[doc(alias = "TIMPER_TIMINC")]
pub type TimperTiminc = crate::Reg<timper_timinc::TimperTimincSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timper_timinc;
#[doc = "TIMCAPT_TIMCNT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt_timcnt::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcapt_timcnt`]
module"]
#[doc(alias = "TIMCAPT_TIMCNT")]
pub type TimcaptTimcnt = crate::Reg<timcapt_timcnt::TimcaptTimcntSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcapt_timcnt;
#[doc = "TRCSTAT_TRCCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcstat_trcctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcstat_trcctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcstat_trcctrl`]
module"]
#[doc(alias = "TRCSTAT_TRCCTRL")]
pub type TrcstatTrcctrl = crate::Reg<trcstat_trcctrl::TrcstatTrcctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcstat_trcctrl;
#[doc = "TRCPAR0_TRCCMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcpar0_trccmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcpar0_trccmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcpar0_trccmd`]
module"]
#[doc(alias = "TRCPAR0_TRCCMD")]
pub type Trcpar0Trccmd = crate::Reg<trcpar0_trccmd::Trcpar0TrccmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcpar0_trccmd;
#[doc = "GPOCTL_TRCPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctl_trcpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctl_trcpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctl_trcpar1`]
module"]
#[doc(alias = "GPOCTL_TRCPAR1")]
pub type GpoctlTrcpar1 = crate::Reg<gpoctl_trcpar1::GpoctlTrcpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctl_trcpar1;
#[doc = "DIVCTL_ANAISOCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divctl_anaisoctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divctl_anaisoctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divctl_anaisoctl`]
module"]
#[doc(alias = "DIVCTL_ANAISOCTL")]
pub type DivctlAnaisoctl = crate::Reg<divctl_anaisoctl::DivctlAnaisoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divctl_anaisoctl;
#[doc = "MAGNACC0_RXCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnacc0_rxctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnacc0_rxctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magnacc0_rxctrl`]
module"]
#[doc(alias = "MAGNACC0_RXCTRL")]
pub type Magnacc0Rxctrl = crate::Reg<magnacc0_rxctrl::Magnacc0RxctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod magnacc0_rxctrl;
#[doc = "RSSI_MAGNACC1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssi_magnacc1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rssi_magnacc1`]
module"]
#[doc(alias = "RSSI_MAGNACC1")]
pub type RssiMagnacc1 = crate::Reg<rssi_magnacc1::RssiMagnacc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rssi_magnacc1;
#[doc = "RFGAIN_RSSIMAX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfgain_rssimax::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfgain_rssimax::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfgain_rssimax`]
module"]
#[doc(alias = "RFGAIN_RSSIMAX")]
pub type RfgainRssimax = crate::Reg<rfgain_rssimax::RfgainRssimaxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfgain_rssimax;
#[doc = "DIVSTA_IFADCSTAT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divsta_ifadcstat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divsta_ifadcstat`]
module"]
#[doc(alias = "DIVSTA_IFADCSTAT")]
pub type DivstaIfadcstat = crate::Reg<divsta_ifadcstat::DivstaIfadcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divsta_ifadcstat;
#[doc = "DIVIDEND (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dividend::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dividend`]
module"]
#[doc(alias = "DIVIDEND")]
pub type Dividend = crate::Reg<dividend::DividendSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dividend;
#[doc = "DIVISOR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divisor::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divisor::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@divisor`]
module"]
#[doc(alias = "DIVISOR")]
pub type Divisor = crate::Reg<divisor::DivisorSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod divisor;
#[doc = "QUOTIENT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`quotient::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@quotient`]
module"]
#[doc(alias = "QUOTIENT")]
pub type Quotient = crate::Reg<quotient::QuotientSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod quotient;
#[doc = "PRODUCT (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`product::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@product`]
module"]
#[doc(alias = "PRODUCT")]
pub type Product = crate::Reg<product::ProductSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod product;
#[doc = "MULTSTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`multsta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@multsta`]
module"]
#[doc(alias = "MULTSTA")]
pub type Multsta = crate::Reg<multsta::MultstaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod multsta;
#[doc = "PA1_MULTCFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa1_multcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa1_multcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa1_multcfg`]
module"]
#[doc(alias = "PA1_MULTCFG")]
pub type Pa1Multcfg = crate::Reg<pa1_multcfg::Pa1MultcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pa1_multcfg;
#[doc = "PA2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa2`]
module"]
#[doc(alias = "PA2")]
pub type Pa2 = crate::Reg<pa2::Pa2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pa2;
