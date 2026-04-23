#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    fwsrc_enable: FwsrcEnable,
    strobes0_init: Strobes0Init,
    evt0_irq: Evt0Irq,
    evtmsk0_evt1: Evtmsk0Evt1,
    evtclr0_evtmsk1: Evtclr0Evtmsk1,
    pdreq_evtclr1: PdreqEvtclr1,
    mcedatout0_api: Mcedatout0Api,
    mcecmdout_mcedatin0: McecmdoutMcedatin0,
    mdmapi_mcecmdin: MdmapiMcecmdin,
    freq_mdmmsgbox: FreqMdmmsgbox,
    rfedatout0_mdmlqi: Rfedatout0Mdmlqi,
    rfecmdout_rfedatin0: RfecmdoutRfedatin0,
    rfeapi_rfecmdin: RfeapiRfecmdin,
    rfecmdpar1_rfecmdpar0: Rfecmdpar1Rfecmdpar0,
    rferssi_rfemsgbox: RferssiRfemsgbox,
    rferfgain_rferssimax: RferfgainRferssimax,
    mdmsynca: Mdmsynca,
    mdmsyncb: Mdmsyncb,
    mdmcmdpar1_mdmcmdpar0: Mdmcmdpar1Mdmcmdpar0,
    mdmcmdpar2: Mdmcmdpar2,
    poly0: Poly0,
    poly1: Poly1,
    fcfg0_phacfg: Fcfg0Phacfg,
    fcfg2_fcfg1: Fcfg2Fcfg1,
    fcfg4_fcfg3: Fcfg4Fcfg3,
    rxfwbthrs_fcfg5: RxfwbthrsFcfg5,
    txfwbthrs_rxfrbthrs: TxfwbthrsRxfrbthrs,
    timctl_txfrbthrs: TimctlTxfrbthrs,
    timper0_timpre: Timper0Timpre,
    timcapt0_timper1: Timcapt0Timper1,
    timcapt1: Timcapt1,
    _reserved31: [u8; 0x04],
    trcstat_trcctl: TrcstatTrcctl,
    trcpar0_trccmd: Trcpar0Trccmd,
    gpoctrl_trcpar1: GpoctrlTrcpar1,
    mdmfrd_mdmfwr: MdmfrdMdmfwr,
    mdmfrdctl_mdmfwrctl: MdmfrdctlMdmfwrctl,
    mdmfsta_mdmfcfg: MdmfstaMdmfcfg,
    phasta: Phasta,
    lfsr0: Lfsr0,
    lfsr0br: Lfsr0br,
    lfsr1: Lfsr1,
    lfsr1br: Lfsr1br,
    lfsr0n_lfsr0inl: Lfsr0nLfsr0inl,
    phaout0_lfsr0inm: Phaout0Lfsr0inm,
    lfsr1n_lfsr1inl: Lfsr1nLfsr1inl,
    phaout0br_lfsr1inm: Phaout0brLfsr1inm,
    _reserved46: [u8; 0x04],
    systim0: Systim0,
    systim1: Systim1,
    systim2: Systim2,
    gpi: Gpi,
    fstat_fcmd: FstatFcmd,
    rxfrp_rxfwp: RxfrpRxfwp,
    rxfsrp_rxfswp: RxfsrpRxfswp,
    txfrp_txfwp: TxfrpTxfwp,
    txfsrp_txfswp: TxfsrpTxfswp,
    rxfreadable_rxfwritable: RxfreadableRxfwritable,
    txfreadable_txfwritable: TxfreadableTxfwritable,
    rxfbwr_rxfbrd: RxfbwrRxfbrd,
    txfbwr_txfbrd: TxfbwrTxfbrd,
    rxfhwr_rxfhrd: RxfhwrRxfhrd,
    txfhwr_txfhrd: TxfhwrTxfhrd,
}
impl RegisterBlock {
    #[doc = "0x00 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fwsrc_enable(&self) -> &FwsrcEnable {
        &self.fwsrc_enable
    }
    #[doc = "0x04 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strobes0_init(&self) -> &Strobes0Init {
        &self.strobes0_init
    }
    #[doc = "0x08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt0_irq(&self) -> &Evt0Irq {
        &self.evt0_irq
    }
    #[doc = "0x0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk0_evt1(&self) -> &Evtmsk0Evt1 {
        &self.evtmsk0_evt1
    }
    #[doc = "0x10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr0_evtmsk1(&self) -> &Evtclr0Evtmsk1 {
        &self.evtclr0_evtmsk1
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pdreq_evtclr1(&self) -> &PdreqEvtclr1 {
        &self.pdreq_evtclr1
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcedatout0_api(&self) -> &Mcedatout0Api {
        &self.mcedatout0_api
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcecmdout_mcedatin0(&self) -> &McecmdoutMcedatin0 {
        &self.mcecmdout_mcedatin0
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmapi_mcecmdin(&self) -> &MdmapiMcecmdin {
        &self.mdmapi_mcecmdin
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn freq_mdmmsgbox(&self) -> &FreqMdmmsgbox {
        &self.freq_mdmmsgbox
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatout0_mdmlqi(&self) -> &Rfedatout0Mdmlqi {
        &self.rfedatout0_mdmlqi
    }
    #[doc = "0x2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdout_rfedatin0(&self) -> &RfecmdoutRfedatin0 {
        &self.rfecmdout_rfedatin0
    }
    #[doc = "0x30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfeapi_rfecmdin(&self) -> &RfeapiRfecmdin {
        &self.rfeapi_rfecmdin
    }
    #[doc = "0x34 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdpar1_rfecmdpar0(&self) -> &Rfecmdpar1Rfecmdpar0 {
        &self.rfecmdpar1_rfecmdpar0
    }
    #[doc = "0x38 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rferssi_rfemsgbox(&self) -> &RferssiRfemsgbox {
        &self.rferssi_rfemsgbox
    }
    #[doc = "0x3c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rferfgain_rferssimax(&self) -> &RferfgainRferssimax {
        &self.rferfgain_rferssimax
    }
    #[doc = "0x40 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmsynca(&self) -> &Mdmsynca {
        &self.mdmsynca
    }
    #[doc = "0x44 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmsyncb(&self) -> &Mdmsyncb {
        &self.mdmsyncb
    }
    #[doc = "0x48 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmcmdpar1_mdmcmdpar0(&self) -> &Mdmcmdpar1Mdmcmdpar0 {
        &self.mdmcmdpar1_mdmcmdpar0
    }
    #[doc = "0x4c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmcmdpar2(&self) -> &Mdmcmdpar2 {
        &self.mdmcmdpar2
    }
    #[doc = "0x50 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn poly0(&self) -> &Poly0 {
        &self.poly0
    }
    #[doc = "0x54 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn poly1(&self) -> &Poly1 {
        &self.poly1
    }
    #[doc = "0x58 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg0_phacfg(&self) -> &Fcfg0Phacfg {
        &self.fcfg0_phacfg
    }
    #[doc = "0x5c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg2_fcfg1(&self) -> &Fcfg2Fcfg1 {
        &self.fcfg2_fcfg1
    }
    #[doc = "0x60 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fcfg4_fcfg3(&self) -> &Fcfg4Fcfg3 {
        &self.fcfg4_fcfg3
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfwbthrs_fcfg5(&self) -> &RxfwbthrsFcfg5 {
        &self.rxfwbthrs_fcfg5
    }
    #[doc = "0x68 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfwbthrs_rxfrbthrs(&self) -> &TxfwbthrsRxfrbthrs {
        &self.txfwbthrs_rxfrbthrs
    }
    #[doc = "0x6c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl_txfrbthrs(&self) -> &TimctlTxfrbthrs {
        &self.timctl_txfrbthrs
    }
    #[doc = "0x70 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper0_timpre(&self) -> &Timper0Timpre {
        &self.timper0_timpre
    }
    #[doc = "0x74 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt0_timper1(&self) -> &Timcapt0Timper1 {
        &self.timcapt0_timper1
    }
    #[doc = "0x78 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt1(&self) -> &Timcapt1 {
        &self.timcapt1
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcstat_trcctl(&self) -> &TrcstatTrcctl {
        &self.trcstat_trcctl
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn trcpar0_trccmd(&self) -> &Trcpar0Trccmd {
        &self.trcpar0_trccmd
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctrl_trcpar1(&self) -> &GpoctrlTrcpar1 {
        &self.gpoctrl_trcpar1
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfrd_mdmfwr(&self) -> &MdmfrdMdmfwr {
        &self.mdmfrd_mdmfwr
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfrdctl_mdmfwrctl(&self) -> &MdmfrdctlMdmfwrctl {
        &self.mdmfrdctl_mdmfwrctl
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mdmfsta_mdmfcfg(&self) -> &MdmfstaMdmfcfg {
        &self.mdmfsta_mdmfcfg
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phasta(&self) -> &Phasta {
        &self.phasta
    }
    #[doc = "0x9c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0(&self) -> &Lfsr0 {
        &self.lfsr0
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0br(&self) -> &Lfsr0br {
        &self.lfsr0br
    }
    #[doc = "0xa4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1(&self) -> &Lfsr1 {
        &self.lfsr1
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1br(&self) -> &Lfsr1br {
        &self.lfsr1br
    }
    #[doc = "0xac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr0n_lfsr0inl(&self) -> &Lfsr0nLfsr0inl {
        &self.lfsr0n_lfsr0inl
    }
    #[doc = "0xb0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phaout0_lfsr0inm(&self) -> &Phaout0Lfsr0inm {
        &self.phaout0_lfsr0inm
    }
    #[doc = "0xb4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn lfsr1n_lfsr1inl(&self) -> &Lfsr1nLfsr1inl {
        &self.lfsr1n_lfsr1inl
    }
    #[doc = "0xb8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn phaout0br_lfsr1inm(&self) -> &Phaout0brLfsr1inm {
        &self.phaout0br_lfsr1inm
    }
    #[doc = "0xc0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim0(&self) -> &Systim0 {
        &self.systim0
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim1(&self) -> &Systim1 {
        &self.systim1
    }
    #[doc = "0xc8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systim2(&self) -> &Systim2 {
        &self.systim2
    }
    #[doc = "0xcc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpi(&self) -> &Gpi {
        &self.gpi
    }
    #[doc = "0xd0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fstat_fcmd(&self) -> &FstatFcmd {
        &self.fstat_fcmd
    }
    #[doc = "0xd4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfrp_rxfwp(&self) -> &RxfrpRxfwp {
        &self.rxfrp_rxfwp
    }
    #[doc = "0xd8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfsrp_rxfswp(&self) -> &RxfsrpRxfswp {
        &self.rxfsrp_rxfswp
    }
    #[doc = "0xdc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfrp_txfwp(&self) -> &TxfrpTxfwp {
        &self.txfrp_txfwp
    }
    #[doc = "0xe0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfsrp_txfswp(&self) -> &TxfsrpTxfswp {
        &self.txfsrp_txfswp
    }
    #[doc = "0xe4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfreadable_rxfwritable(&self) -> &RxfreadableRxfwritable {
        &self.rxfreadable_rxfwritable
    }
    #[doc = "0xe8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfreadable_txfwritable(&self) -> &TxfreadableTxfwritable {
        &self.txfreadable_txfwritable
    }
    #[doc = "0xec - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfbwr_rxfbrd(&self) -> &RxfbwrRxfbrd {
        &self.rxfbwr_rxfbrd
    }
    #[doc = "0xf0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfbwr_txfbrd(&self) -> &TxfbwrTxfbrd {
        &self.txfbwr_txfbrd
    }
    #[doc = "0xf4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rxfhwr_rxfhrd(&self) -> &RxfhwrRxfhrd {
        &self.rxfhwr_rxfhrd
    }
    #[doc = "0xf8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn txfhwr_txfhrd(&self) -> &TxfhwrTxfhrd {
        &self.txfhwr_txfhrd
    }
}
#[doc = "FWSRC_ENABLE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc_enable::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc_enable::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fwsrc_enable`]
module"]
#[doc(alias = "FWSRC_ENABLE")]
pub type FwsrcEnable = crate::Reg<fwsrc_enable::FwsrcEnableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fwsrc_enable;
#[doc = "STROBES0_INIT (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strobes0_init::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strobes0_init`]
module"]
#[doc(alias = "STROBES0_INIT")]
pub type Strobes0Init = crate::Reg<strobes0_init::Strobes0InitSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strobes0_init;
#[doc = "EVT0_IRQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt0_irq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evt0_irq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt0_irq`]
module"]
#[doc(alias = "EVT0_IRQ")]
pub type Evt0Irq = crate::Reg<evt0_irq::Evt0IrqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt0_irq;
#[doc = "EVTMSK0_EVT1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk0_evt1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk0_evt1`]
module"]
#[doc(alias = "EVTMSK0_EVT1")]
pub type Evtmsk0Evt1 = crate::Reg<evtmsk0_evt1::Evtmsk0Evt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk0_evt1;
#[doc = "EVTCLR0_EVTMSK1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtclr0_evtmsk1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr0_evtmsk1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr0_evtmsk1`]
module"]
#[doc(alias = "EVTCLR0_EVTMSK1")]
pub type Evtclr0Evtmsk1 = crate::Reg<evtclr0_evtmsk1::Evtclr0Evtmsk1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr0_evtmsk1;
#[doc = "PDREQ_EVTCLR1 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq_evtclr1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdreq_evtclr1`]
module"]
#[doc(alias = "PDREQ_EVTCLR1")]
pub type PdreqEvtclr1 = crate::Reg<pdreq_evtclr1::PdreqEvtclr1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pdreq_evtclr1;
#[doc = "MCEDATOUT0_API (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatout0_api::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcedatout0_api::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcedatout0_api`]
module"]
#[doc(alias = "MCEDATOUT0_API")]
pub type Mcedatout0Api = crate::Reg<mcedatout0_api::Mcedatout0ApiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcedatout0_api;
#[doc = "MCECMDOUT_MCEDATIN0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcecmdout_mcedatin0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcecmdout_mcedatin0`]
module"]
#[doc(alias = "MCECMDOUT_MCEDATIN0")]
pub type McecmdoutMcedatin0 = crate::Reg<mcecmdout_mcedatin0::McecmdoutMcedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcecmdout_mcedatin0;
#[doc = "MDMAPI_MCECMDIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmapi_mcecmdin::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmapi_mcecmdin`]
module"]
#[doc(alias = "MDMAPI_MCECMDIN")]
pub type MdmapiMcecmdin = crate::Reg<mdmapi_mcecmdin::MdmapiMcecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmapi_mcecmdin;
#[doc = "FREQ_MDMMSGBOX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`freq_mdmmsgbox::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_mdmmsgbox`]
module"]
#[doc(alias = "FREQ_MDMMSGBOX")]
pub type FreqMdmmsgbox = crate::Reg<freq_mdmmsgbox::FreqMdmmsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod freq_mdmmsgbox;
#[doc = "RFEDATOUT0_MDMLQI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatout0_mdmlqi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfedatout0_mdmlqi`]
module"]
#[doc(alias = "RFEDATOUT0_MDMLQI")]
pub type Rfedatout0Mdmlqi = crate::Reg<rfedatout0_mdmlqi::Rfedatout0MdmlqiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfedatout0_mdmlqi;
#[doc = "RFECMDOUT_RFEDATIN0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdout_rfedatin0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdout_rfedatin0`]
module"]
#[doc(alias = "RFECMDOUT_RFEDATIN0")]
pub type RfecmdoutRfedatin0 = crate::Reg<rfecmdout_rfedatin0::RfecmdoutRfedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdout_rfedatin0;
#[doc = "RFEAPI_RFECMDIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfeapi_rfecmdin::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfeapi_rfecmdin`]
module"]
#[doc(alias = "RFEAPI_RFECMDIN")]
pub type RfeapiRfecmdin = crate::Reg<rfeapi_rfecmdin::RfeapiRfecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfeapi_rfecmdin;
#[doc = "RFECMDPAR1_RFECMDPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdpar1_rfecmdpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdpar1_rfecmdpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdpar1_rfecmdpar0`]
module"]
#[doc(alias = "RFECMDPAR1_RFECMDPAR0")]
pub type Rfecmdpar1Rfecmdpar0 = crate::Reg<rfecmdpar1_rfecmdpar0::Rfecmdpar1Rfecmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdpar1_rfecmdpar0;
#[doc = "RFERSSI_RFEMSGBOX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferssi_rfemsgbox::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rferssi_rfemsgbox`]
module"]
#[doc(alias = "RFERSSI_RFEMSGBOX")]
pub type RferssiRfemsgbox = crate::Reg<rferssi_rfemsgbox::RferssiRfemsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rferssi_rfemsgbox;
#[doc = "RFERFGAIN_RFERSSIMAX (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferfgain_rferssimax::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rferfgain_rferssimax`]
module"]
#[doc(alias = "RFERFGAIN_RFERSSIMAX")]
pub type RferfgainRferssimax = crate::Reg<rferfgain_rferssimax::RferfgainRferssimaxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rferfgain_rferssimax;
#[doc = "MDMSYNCA (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsynca::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsynca::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmsynca`]
module"]
#[doc(alias = "MDMSYNCA")]
pub type Mdmsynca = crate::Reg<mdmsynca::MdmsyncaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmsynca;
#[doc = "MDMSYNCB (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmsyncb`]
module"]
#[doc(alias = "MDMSYNCB")]
pub type Mdmsyncb = crate::Reg<mdmsyncb::MdmsyncbSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmsyncb;
#[doc = "MDMCMDPAR1_MDMCMDPAR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmcmdpar1_mdmcmdpar0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmcmdpar1_mdmcmdpar0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmcmdpar1_mdmcmdpar0`]
module"]
#[doc(alias = "MDMCMDPAR1_MDMCMDPAR0")]
pub type Mdmcmdpar1Mdmcmdpar0 = crate::Reg<mdmcmdpar1_mdmcmdpar0::Mdmcmdpar1Mdmcmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmcmdpar1_mdmcmdpar0;
#[doc = "MDMCMDPAR2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmcmdpar2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmcmdpar2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmcmdpar2`]
module"]
#[doc(alias = "MDMCMDPAR2")]
pub type Mdmcmdpar2 = crate::Reg<mdmcmdpar2::Mdmcmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmcmdpar2;
#[doc = "POLY0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`poly0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`poly0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@poly0`]
module"]
#[doc(alias = "POLY0")]
pub type Poly0 = crate::Reg<poly0::Poly0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod poly0;
#[doc = "POLY1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`poly1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`poly1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@poly1`]
module"]
#[doc(alias = "POLY1")]
pub type Poly1 = crate::Reg<poly1::Poly1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod poly1;
#[doc = "FCFG0_PHACFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg0_phacfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg0_phacfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg0_phacfg`]
module"]
#[doc(alias = "FCFG0_PHACFG")]
pub type Fcfg0Phacfg = crate::Reg<fcfg0_phacfg::Fcfg0PhacfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg0_phacfg;
#[doc = "FCFG2_FCFG1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg2_fcfg1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg2_fcfg1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg2_fcfg1`]
module"]
#[doc(alias = "FCFG2_FCFG1")]
pub type Fcfg2Fcfg1 = crate::Reg<fcfg2_fcfg1::Fcfg2Fcfg1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg2_fcfg1;
#[doc = "FCFG4_FCFG3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg4_fcfg3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg4_fcfg3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcfg4_fcfg3`]
module"]
#[doc(alias = "FCFG4_FCFG3")]
pub type Fcfg4Fcfg3 = crate::Reg<fcfg4_fcfg3::Fcfg4Fcfg3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fcfg4_fcfg3;
#[doc = "RXFWBTHRS_FCFG5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfwbthrs_fcfg5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfwbthrs_fcfg5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfwbthrs_fcfg5`]
module"]
#[doc(alias = "RXFWBTHRS_FCFG5")]
pub type RxfwbthrsFcfg5 = crate::Reg<rxfwbthrs_fcfg5::RxfwbthrsFcfg5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfwbthrs_fcfg5;
#[doc = "TXFWBTHRS_RXFRBTHRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwbthrs_rxfrbthrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfwbthrs_rxfrbthrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfwbthrs_rxfrbthrs`]
module"]
#[doc(alias = "TXFWBTHRS_RXFRBTHRS")]
pub type TxfwbthrsRxfrbthrs = crate::Reg<txfwbthrs_rxfrbthrs::TxfwbthrsRxfrbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfwbthrs_rxfrbthrs;
#[doc = "TIMCTL_TXFRBTHRS (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl_txfrbthrs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timctl_txfrbthrs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timctl_txfrbthrs`]
module"]
#[doc(alias = "TIMCTL_TXFRBTHRS")]
pub type TimctlTxfrbthrs = crate::Reg<timctl_txfrbthrs::TimctlTxfrbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timctl_txfrbthrs;
#[doc = "TIMPER0_TIMPRE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timper0_timpre::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timper0_timpre::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timper0_timpre`]
module"]
#[doc(alias = "TIMPER0_TIMPRE")]
pub type Timper0Timpre = crate::Reg<timper0_timpre::Timper0TimpreSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timper0_timpre;
#[doc = "TIMCAPT0_TIMPER1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt0_timper1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timcapt0_timper1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcapt0_timper1`]
module"]
#[doc(alias = "TIMCAPT0_TIMPER1")]
pub type Timcapt0Timper1 = crate::Reg<timcapt0_timper1::Timcapt0Timper1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcapt0_timper1;
#[doc = "TIMCAPT1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timcapt1`]
module"]
#[doc(alias = "TIMCAPT1")]
pub type Timcapt1 = crate::Reg<timcapt1::Timcapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timcapt1;
#[doc = "TRCSTAT_TRCCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcstat_trcctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcstat_trcctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcstat_trcctl`]
module"]
#[doc(alias = "TRCSTAT_TRCCTL")]
pub type TrcstatTrcctl = crate::Reg<trcstat_trcctl::TrcstatTrcctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcstat_trcctl;
#[doc = "TRCPAR0_TRCCMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcpar0_trccmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcpar0_trccmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@trcpar0_trccmd`]
module"]
#[doc(alias = "TRCPAR0_TRCCMD")]
pub type Trcpar0Trccmd = crate::Reg<trcpar0_trccmd::Trcpar0TrccmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod trcpar0_trccmd;
#[doc = "GPOCTRL_TRCPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl_trcpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl_trcpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctrl_trcpar1`]
module"]
#[doc(alias = "GPOCTRL_TRCPAR1")]
pub type GpoctrlTrcpar1 = crate::Reg<gpoctrl_trcpar1::GpoctrlTrcpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctrl_trcpar1;
#[doc = "MDMFRD_MDMFWR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfrd_mdmfwr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfrd_mdmfwr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfrd_mdmfwr`]
module"]
#[doc(alias = "MDMFRD_MDMFWR")]
pub type MdmfrdMdmfwr = crate::Reg<mdmfrd_mdmfwr::MdmfrdMdmfwrSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfrd_mdmfwr;
#[doc = "MDMFRDCTL_MDMFWRCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfrdctl_mdmfwrctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfrdctl_mdmfwrctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfrdctl_mdmfwrctl`]
module"]
#[doc(alias = "MDMFRDCTL_MDMFWRCTL")]
pub type MdmfrdctlMdmfwrctl = crate::Reg<mdmfrdctl_mdmfwrctl::MdmfrdctlMdmfwrctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfrdctl_mdmfwrctl;
#[doc = "MDMFSTA_MDMFCFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfsta_mdmfcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfsta_mdmfcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mdmfsta_mdmfcfg`]
module"]
#[doc(alias = "MDMFSTA_MDMFCFG")]
pub type MdmfstaMdmfcfg = crate::Reg<mdmfsta_mdmfcfg::MdmfstaMdmfcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mdmfsta_mdmfcfg;
#[doc = "PHASTA (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phasta::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phasta`]
module"]
#[doc(alias = "PHASTA")]
pub type Phasta = crate::Reg<phasta::PhastaSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phasta;
#[doc = "LFSR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0`]
module"]
#[doc(alias = "LFSR0")]
pub type Lfsr0 = crate::Reg<lfsr0::Lfsr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0;
#[doc = "LFSR0BR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0br::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0br::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0br`]
module"]
#[doc(alias = "LFSR0BR")]
pub type Lfsr0br = crate::Reg<lfsr0br::Lfsr0brSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0br;
#[doc = "LFSR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1`]
module"]
#[doc(alias = "LFSR1")]
pub type Lfsr1 = crate::Reg<lfsr1::Lfsr1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1;
#[doc = "LFSR1BR (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1br::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1br::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1br`]
module"]
#[doc(alias = "LFSR1BR")]
pub type Lfsr1br = crate::Reg<lfsr1br::Lfsr1brSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1br;
#[doc = "LFSR0N_LFSR0INL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0n_lfsr0inl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0n_lfsr0inl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr0n_lfsr0inl`]
module"]
#[doc(alias = "LFSR0N_LFSR0INL")]
pub type Lfsr0nLfsr0inl = crate::Reg<lfsr0n_lfsr0inl::Lfsr0nLfsr0inlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr0n_lfsr0inl;
#[doc = "PHAOUT0_LFSR0INM (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phaout0_lfsr0inm::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phaout0_lfsr0inm`]
module"]
#[doc(alias = "PHAOUT0_LFSR0INM")]
pub type Phaout0Lfsr0inm = crate::Reg<phaout0_lfsr0inm::Phaout0Lfsr0inmSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phaout0_lfsr0inm;
#[doc = "LFSR1N_LFSR1INL (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1n_lfsr1inl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lfsr1n_lfsr1inl`]
module"]
#[doc(alias = "LFSR1N_LFSR1INL")]
pub type Lfsr1nLfsr1inl = crate::Reg<lfsr1n_lfsr1inl::Lfsr1nLfsr1inlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod lfsr1n_lfsr1inl;
#[doc = "PHAOUT0BR_LFSR1INM (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phaout0br_lfsr1inm::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phaout0br_lfsr1inm::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phaout0br_lfsr1inm`]
module"]
#[doc(alias = "PHAOUT0BR_LFSR1INM")]
pub type Phaout0brLfsr1inm = crate::Reg<phaout0br_lfsr1inm::Phaout0brLfsr1inmSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod phaout0br_lfsr1inm;
#[doc = "SYSTIM0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim0`]
module"]
#[doc(alias = "SYSTIM0")]
pub type Systim0 = crate::Reg<systim0::Systim0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim0;
#[doc = "SYSTIM1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim1`]
module"]
#[doc(alias = "SYSTIM1")]
pub type Systim1 = crate::Reg<systim1::Systim1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim1;
#[doc = "SYSTIM2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systim2`]
module"]
#[doc(alias = "SYSTIM2")]
pub type Systim2 = crate::Reg<systim2::Systim2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systim2;
#[doc = "GPI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpi`]
module"]
#[doc(alias = "GPI")]
pub type Gpi = crate::Reg<gpi::GpiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpi;
#[doc = "FSTAT_FCMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fstat_fcmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fstat_fcmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fstat_fcmd`]
module"]
#[doc(alias = "FSTAT_FCMD")]
pub type FstatFcmd = crate::Reg<fstat_fcmd::FstatFcmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fstat_fcmd;
#[doc = "RXFRP_RXFWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfrp_rxfwp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfrp_rxfwp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfrp_rxfwp`]
module"]
#[doc(alias = "RXFRP_RXFWP")]
pub type RxfrpRxfwp = crate::Reg<rxfrp_rxfwp::RxfrpRxfwpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfrp_rxfwp;
#[doc = "RXFSRP_RXFSWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfsrp_rxfswp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfsrp_rxfswp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfsrp_rxfswp`]
module"]
#[doc(alias = "RXFSRP_RXFSWP")]
pub type RxfsrpRxfswp = crate::Reg<rxfsrp_rxfswp::RxfsrpRxfswpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfsrp_rxfswp;
#[doc = "TXFRP_TXFWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfrp_txfwp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfrp_txfwp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfrp_txfwp`]
module"]
#[doc(alias = "TXFRP_TXFWP")]
pub type TxfrpTxfwp = crate::Reg<txfrp_txfwp::TxfrpTxfwpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfrp_txfwp;
#[doc = "TXFSRP_TXFSWP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfsrp_txfswp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfsrp_txfswp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfsrp_txfswp`]
module"]
#[doc(alias = "TXFSRP_TXFSWP")]
pub type TxfsrpTxfswp = crate::Reg<txfsrp_txfswp::TxfsrpTxfswpSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfsrp_txfswp;
#[doc = "RXFREADABLE_RXFWRITABLE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfreadable_rxfwritable::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfreadable_rxfwritable`]
module"]
#[doc(alias = "RXFREADABLE_RXFWRITABLE")]
pub type RxfreadableRxfwritable = crate::Reg<rxfreadable_rxfwritable::RxfreadableRxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfreadable_rxfwritable;
#[doc = "TXFREADABLE_TXFWRITABLE (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfreadable_txfwritable::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfreadable_txfwritable`]
module"]
#[doc(alias = "TXFREADABLE_TXFWRITABLE")]
pub type TxfreadableTxfwritable = crate::Reg<txfreadable_txfwritable::TxfreadableTxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfreadable_txfwritable;
#[doc = "RXFBWR_RXFBRD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfbwr_rxfbrd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfbwr_rxfbrd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfbwr_rxfbrd`]
module"]
#[doc(alias = "RXFBWR_RXFBRD")]
pub type RxfbwrRxfbrd = crate::Reg<rxfbwr_rxfbrd::RxfbwrRxfbrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfbwr_rxfbrd;
#[doc = "TXFBWR_TXFBRD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfbwr_txfbrd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfbwr_txfbrd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfbwr_txfbrd`]
module"]
#[doc(alias = "TXFBWR_TXFBRD")]
pub type TxfbwrTxfbrd = crate::Reg<txfbwr_txfbrd::TxfbwrTxfbrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfbwr_txfbrd;
#[doc = "RXFHWR_RXFHRD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfhwr_rxfhrd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfhwr_rxfhrd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxfhwr_rxfhrd`]
module"]
#[doc(alias = "RXFHWR_RXFHRD")]
pub type RxfhwrRxfhrd = crate::Reg<rxfhwr_rxfhrd::RxfhwrRxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rxfhwr_rxfhrd;
#[doc = "TXFHWR_TXFHRD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfhwr_txfhrd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfhwr_txfhrd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txfhwr_txfhrd`]
module"]
#[doc(alias = "TXFHWR_TXFHRD")]
pub type TxfhwrTxfhrd = crate::Reg<txfhwr_txfhrd::TxfhwrTxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod txfhwr_txfhrd;
