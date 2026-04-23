#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    fwsrc_enable: FwsrcEnable,
    init: Init,
    demenable1_demenable0: Demenable1Demenable0,
    deminit1_deminit0: Deminit1Deminit0,
    strb1_strb0: Strb1Strb0,
    evt1_evt0: Evt1Evt0,
    evt2: Evt2,
    evtmsk1_evtmsk0: Evtmsk1Evtmsk0,
    evtmsk2: Evtmsk2,
    evtclr1_evtclr0: Evtclr1Evtclr0,
    evtclr2: Evtclr2,
    api_pdreq: ApiPdreq,
    cmdpar1_cmdpar0: Cmdpar1Cmdpar0,
    msgbox_cmdpar2: MsgboxCmdpar2,
    fifowr_freq: FifowrFreq,
    fiford: Fiford,
    fifordctrl_fifowrctrl: FifordctrlFifowrctrl,
    fifosta_pbedatout1: FifostaPbedatout1,
    rfedatin0_rfedatout0: Rfedatin0Rfedatout0,
    rfecmdin_rfecmdout: RfecmdinRfecmdout,
    pbedatin0_pbedatout0: Pbedatin0Pbedatout0,
    pbecmdin_pbecmdout: PbecmdinPbecmdout,
    pbeevtmux_lqiest: PbeevtmuxLqiest,
    systimevtmux1_systimevtmux0: Systimevtmux1Systimevtmux0,
    modprectrl_adcdigconf: ModprectrlAdcdigconf,
    modsymmap1_modsymmap0: Modsymmap1Modsymmap0,
    baud_modsofttx: BaudModsofttx,
    modmain_baudpre: ModmainBaudpre,
    demmisc1_demmisc0: Demmisc1Demmisc0,
    demmisc3_demmisc2: Demmisc3Demmisc2,
    demdsbu_demiqmc0: DemdsbuDemiqmc0,
    demcodc0_demdsbu2: Demcodc0Demdsbu2,
    demfexb0_demfidc0: Demfexb0Demfidc0,
    demmafi0_demfife0: Demmafi0Demfife0,
    demmafi2_demmafi1: Demmafi2Demmafi1,
    demc1be1_demc1be0: Demc1be1Demc1be0,
    spare0_demc1be2: Spare0Demc1be2,
    spare2_spare1: Spare2Spare1,
    demswqu0_spare3: Demswqu0Spare3,
    demc1beref1_demc1beref0: Demc1beref1Demc1beref0,
    demc1beref3_demc1beref2: Demc1beref3Demc1beref2,
    modpreamble_modctrl: ModpreambleModctrl,
    demfrac1_demfrac0: Demfrac1Demfrac0,
    demfrac3_demfrac2: Demfrac3Demfrac2,
    demcodc2_demcodc1: Demcodc2Demcodc1,
    demfidc2_demfidc1: Demfidc2Demfidc1,
    demmafc0_demfife1: Demmafc0Demfife1,
    demswimbal_demmafi4: DemswimbalDemmafi4,
    demdebug_demsoftpdiff: DemdebugDemsoftpdiff,
    vitcompute_vitctrl: VitcomputeVitctrl,
    vitstate_vitapmrdback: VitstateVitapmrdback,
    vitbrmetric32_vitbrmetric10: Vitbrmetric32Vitbrmetric10,
    vitbrmetric76_vitbrmetric54: Vitbrmetric76Vitbrmetric54,
    demd2xb0_demdsxb0: Demd2xb0Demdsxb0,
    _reserved54: [u8; 0x18],
    timctl: Timctl,
    timper_timinc: TimperTiminc,
    timcapt_timcnt: TimcaptTimcnt,
    count1in_timebase: Count1inTimebase,
    count1res: Count1res,
    brmacc2_brmacc1: Brmacc2Brmacc1,
    mcetrcstat_mcetrcctrl: McetrcstatMcetrcctrl,
    mcetrcpar0_mcetrccmd: Mcetrcpar0Mcetrccmd,
    rdcapt0_mcetrcpar1: Rdcapt0Mcetrcpar1,
    fecapt0_rdcapt1: Fecapt0Rdcapt1,
    dscapt0_fecapt1: Dscapt0Fecapt1,
    dscapt2_dscapt1: Dscapt2Dscapt1,
    demswqu1_dscapt3: Demswqu1Dscapt3,
    gpoctrl1_gpoctrl0: Gpoctrl1Gpoctrl0,
    rfemaxrssi_rferssi: RfemaxrssiRferssi,
    sync0_rfedbgain: Sync0Rfedbgain,
    sync2_sync1: Sync2Sync1,
    sync3: Sync3,
    demhdis0: Demhdis0,
    demcohr1_demcohr0: Demcohr1Demcohr0,
    demcohr3_demcohr2: Demcohr3Demcohr2,
    demcohr5_demcohr4: Demcohr5Demcohr4,
    demcohr7_demcohr6: Demcohr7Demcohr6,
    demcohr9_demcohr8: Demcohr9Demcohr8,
    baudcomp: Baudcomp,
    _reserved79: [u8; 0x04],
    demfb2p0_demcmix2: Demfb2p0Demcmix2,
    demfb2p2_demfb2p1: Demfb2p2Demfb2p1,
    demdsbu0: Demdsbu0,
    demdsbu3_demdsbu1: Demdsbu3Demdsbu1,
    demphac1_demphac0: Demphac1Demphac0,
    demphac3_demphac2: Demphac3Demphac2,
    demphac5_demphac4: Demphac5Demphac4,
    demphac7_demphac6: Demphac7Demphac6,
    demphac9_demphac8: Demphac9Demphac8,
    demc1beref5_demc1beref4: Demc1beref5Demc1beref4,
    demc1beref7_demc1beref6: Demc1beref7Demc1beref6,
    demc1be4_demc1be3: Demc1be4Demc1be3,
    demc1be6_demc1be5: Demc1be6Demc1be5,
    demc1be8_demc1be7: Demc1be8Demc1be7,
    demc1be10_demc1be9: Demc1be10Demc1be9,
    demc1be12_demc1be11: Demc1be12Demc1be11,
    demc1be14_demc1be13: Demc1be14Demc1be13,
    demc1be15: Demc1be15,
    _reserved97: [u8; 0x04],
    demc1be20: Demc1be20,
    strb2: Strb2,
    evtmsk3_evt3: Evtmsk3Evt3,
    evtclr3: Evtclr3,
}
impl RegisterBlock {
    #[doc = "0x00 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fwsrc_enable(&self) -> &FwsrcEnable {
        &self.fwsrc_enable
    }
    #[doc = "0x04 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn init(&self) -> &Init {
        &self.init
    }
    #[doc = "0x08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demenable1_demenable0(&self) -> &Demenable1Demenable0 {
        &self.demenable1_demenable0
    }
    #[doc = "0x0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn deminit1_deminit0(&self) -> &Deminit1Deminit0 {
        &self.deminit1_deminit0
    }
    #[doc = "0x10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb1_strb0(&self) -> &Strb1Strb0 {
        &self.strb1_strb0
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt1_evt0(&self) -> &Evt1Evt0 {
        &self.evt1_evt0
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evt2(&self) -> &Evt2 {
        &self.evt2
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk1_evtmsk0(&self) -> &Evtmsk1Evtmsk0 {
        &self.evtmsk1_evtmsk0
    }
    #[doc = "0x20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk2(&self) -> &Evtmsk2 {
        &self.evtmsk2
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr1_evtclr0(&self) -> &Evtclr1Evtclr0 {
        &self.evtclr1_evtclr0
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr2(&self) -> &Evtclr2 {
        &self.evtclr2
    }
    #[doc = "0x2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn api_pdreq(&self) -> &ApiPdreq {
        &self.api_pdreq
    }
    #[doc = "0x30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cmdpar1_cmdpar0(&self) -> &Cmdpar1Cmdpar0 {
        &self.cmdpar1_cmdpar0
    }
    #[doc = "0x34 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn msgbox_cmdpar2(&self) -> &MsgboxCmdpar2 {
        &self.msgbox_cmdpar2
    }
    #[doc = "0x38 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifowr_freq(&self) -> &FifowrFreq {
        &self.fifowr_freq
    }
    #[doc = "0x3c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fiford(&self) -> &Fiford {
        &self.fiford
    }
    #[doc = "0x40 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifordctrl_fifowrctrl(&self) -> &FifordctrlFifowrctrl {
        &self.fifordctrl_fifowrctrl
    }
    #[doc = "0x44 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fifosta_pbedatout1(&self) -> &FifostaPbedatout1 {
        &self.fifosta_pbedatout1
    }
    #[doc = "0x48 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfedatin0_rfedatout0(&self) -> &Rfedatin0Rfedatout0 {
        &self.rfedatin0_rfedatout0
    }
    #[doc = "0x4c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfecmdin_rfecmdout(&self) -> &RfecmdinRfecmdout {
        &self.rfecmdin_rfecmdout
    }
    #[doc = "0x50 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbedatin0_pbedatout0(&self) -> &Pbedatin0Pbedatout0 {
        &self.pbedatin0_pbedatout0
    }
    #[doc = "0x54 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbecmdin_pbecmdout(&self) -> &PbecmdinPbecmdout {
        &self.pbecmdin_pbecmdout
    }
    #[doc = "0x58 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn pbeevtmux_lqiest(&self) -> &PbeevtmuxLqiest {
        &self.pbeevtmux_lqiest
    }
    #[doc = "0x5c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn systimevtmux1_systimevtmux0(&self) -> &Systimevtmux1Systimevtmux0 {
        &self.systimevtmux1_systimevtmux0
    }
    #[doc = "0x60 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modprectrl_adcdigconf(&self) -> &ModprectrlAdcdigconf {
        &self.modprectrl_adcdigconf
    }
    #[doc = "0x64 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modsymmap1_modsymmap0(&self) -> &Modsymmap1Modsymmap0 {
        &self.modsymmap1_modsymmap0
    }
    #[doc = "0x68 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn baud_modsofttx(&self) -> &BaudModsofttx {
        &self.baud_modsofttx
    }
    #[doc = "0x6c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modmain_baudpre(&self) -> &ModmainBaudpre {
        &self.modmain_baudpre
    }
    #[doc = "0x70 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmisc1_demmisc0(&self) -> &Demmisc1Demmisc0 {
        &self.demmisc1_demmisc0
    }
    #[doc = "0x74 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmisc3_demmisc2(&self) -> &Demmisc3Demmisc2 {
        &self.demmisc3_demmisc2
    }
    #[doc = "0x78 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu_demiqmc0(&self) -> &DemdsbuDemiqmc0 {
        &self.demdsbu_demiqmc0
    }
    #[doc = "0x7c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcodc0_demdsbu2(&self) -> &Demcodc0Demdsbu2 {
        &self.demcodc0_demdsbu2
    }
    #[doc = "0x80 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfexb0_demfidc0(&self) -> &Demfexb0Demfidc0 {
        &self.demfexb0_demfidc0
    }
    #[doc = "0x84 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafi0_demfife0(&self) -> &Demmafi0Demfife0 {
        &self.demmafi0_demfife0
    }
    #[doc = "0x88 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafi2_demmafi1(&self) -> &Demmafi2Demmafi1 {
        &self.demmafi2_demmafi1
    }
    #[doc = "0x8c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be1_demc1be0(&self) -> &Demc1be1Demc1be0 {
        &self.demc1be1_demc1be0
    }
    #[doc = "0x90 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare0_demc1be2(&self) -> &Spare0Demc1be2 {
        &self.spare0_demc1be2
    }
    #[doc = "0x94 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn spare2_spare1(&self) -> &Spare2Spare1 {
        &self.spare2_spare1
    }
    #[doc = "0x98 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demswqu0_spare3(&self) -> &Demswqu0Spare3 {
        &self.demswqu0_spare3
    }
    #[doc = "0x9c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref1_demc1beref0(&self) -> &Demc1beref1Demc1beref0 {
        &self.demc1beref1_demc1beref0
    }
    #[doc = "0xa0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref3_demc1beref2(&self) -> &Demc1beref3Demc1beref2 {
        &self.demc1beref3_demc1beref2
    }
    #[doc = "0xa4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn modpreamble_modctrl(&self) -> &ModpreambleModctrl {
        &self.modpreamble_modctrl
    }
    #[doc = "0xa8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfrac1_demfrac0(&self) -> &Demfrac1Demfrac0 {
        &self.demfrac1_demfrac0
    }
    #[doc = "0xac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfrac3_demfrac2(&self) -> &Demfrac3Demfrac2 {
        &self.demfrac3_demfrac2
    }
    #[doc = "0xb0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcodc2_demcodc1(&self) -> &Demcodc2Demcodc1 {
        &self.demcodc2_demcodc1
    }
    #[doc = "0xb4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfidc2_demfidc1(&self) -> &Demfidc2Demfidc1 {
        &self.demfidc2_demfidc1
    }
    #[doc = "0xb8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demmafc0_demfife1(&self) -> &Demmafc0Demfife1 {
        &self.demmafc0_demfife1
    }
    #[doc = "0xbc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demswimbal_demmafi4(&self) -> &DemswimbalDemmafi4 {
        &self.demswimbal_demmafi4
    }
    #[doc = "0xc0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdebug_demsoftpdiff(&self) -> &DemdebugDemsoftpdiff {
        &self.demdebug_demsoftpdiff
    }
    #[doc = "0xc4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitcompute_vitctrl(&self) -> &VitcomputeVitctrl {
        &self.vitcompute_vitctrl
    }
    #[doc = "0xc8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitstate_vitapmrdback(&self) -> &VitstateVitapmrdback {
        &self.vitstate_vitapmrdback
    }
    #[doc = "0xcc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitbrmetric32_vitbrmetric10(&self) -> &Vitbrmetric32Vitbrmetric10 {
        &self.vitbrmetric32_vitbrmetric10
    }
    #[doc = "0xd0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn vitbrmetric76_vitbrmetric54(&self) -> &Vitbrmetric76Vitbrmetric54 {
        &self.vitbrmetric76_vitbrmetric54
    }
    #[doc = "0xd4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demd2xb0_demdsxb0(&self) -> &Demd2xb0Demdsxb0 {
        &self.demd2xb0_demdsxb0
    }
    #[doc = "0xf0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timctl(&self) -> &Timctl {
        &self.timctl
    }
    #[doc = "0xf4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timper_timinc(&self) -> &TimperTiminc {
        &self.timper_timinc
    }
    #[doc = "0xf8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn timcapt_timcnt(&self) -> &TimcaptTimcnt {
        &self.timcapt_timcnt
    }
    #[doc = "0xfc - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn count1in_timebase(&self) -> &Count1inTimebase {
        &self.count1in_timebase
    }
    #[doc = "0x100 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn count1res(&self) -> &Count1res {
        &self.count1res
    }
    #[doc = "0x104 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn brmacc2_brmacc1(&self) -> &Brmacc2Brmacc1 {
        &self.brmacc2_brmacc1
    }
    #[doc = "0x108 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrcstat_mcetrcctrl(&self) -> &McetrcstatMcetrcctrl {
        &self.mcetrcstat_mcetrcctrl
    }
    #[doc = "0x10c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn mcetrcpar0_mcetrccmd(&self) -> &Mcetrcpar0Mcetrccmd {
        &self.mcetrcpar0_mcetrccmd
    }
    #[doc = "0x110 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rdcapt0_mcetrcpar1(&self) -> &Rdcapt0Mcetrcpar1 {
        &self.rdcapt0_mcetrcpar1
    }
    #[doc = "0x114 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn fecapt0_rdcapt1(&self) -> &Fecapt0Rdcapt1 {
        &self.fecapt0_rdcapt1
    }
    #[doc = "0x118 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dscapt0_fecapt1(&self) -> &Dscapt0Fecapt1 {
        &self.dscapt0_fecapt1
    }
    #[doc = "0x11c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn dscapt2_dscapt1(&self) -> &Dscapt2Dscapt1 {
        &self.dscapt2_dscapt1
    }
    #[doc = "0x120 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demswqu1_dscapt3(&self) -> &Demswqu1Dscapt3 {
        &self.demswqu1_dscapt3
    }
    #[doc = "0x124 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn gpoctrl1_gpoctrl0(&self) -> &Gpoctrl1Gpoctrl0 {
        &self.gpoctrl1_gpoctrl0
    }
    #[doc = "0x128 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn rfemaxrssi_rferssi(&self) -> &RfemaxrssiRferssi {
        &self.rfemaxrssi_rferssi
    }
    #[doc = "0x12c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync0_rfedbgain(&self) -> &Sync0Rfedbgain {
        &self.sync0_rfedbgain
    }
    #[doc = "0x130 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync2_sync1(&self) -> &Sync2Sync1 {
        &self.sync2_sync1
    }
    #[doc = "0x134 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn sync3(&self) -> &Sync3 {
        &self.sync3
    }
    #[doc = "0x138 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demhdis0(&self) -> &Demhdis0 {
        &self.demhdis0
    }
    #[doc = "0x13c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr1_demcohr0(&self) -> &Demcohr1Demcohr0 {
        &self.demcohr1_demcohr0
    }
    #[doc = "0x140 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr3_demcohr2(&self) -> &Demcohr3Demcohr2 {
        &self.demcohr3_demcohr2
    }
    #[doc = "0x144 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr5_demcohr4(&self) -> &Demcohr5Demcohr4 {
        &self.demcohr5_demcohr4
    }
    #[doc = "0x148 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr7_demcohr6(&self) -> &Demcohr7Demcohr6 {
        &self.demcohr7_demcohr6
    }
    #[doc = "0x14c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demcohr9_demcohr8(&self) -> &Demcohr9Demcohr8 {
        &self.demcohr9_demcohr8
    }
    #[doc = "0x150 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn baudcomp(&self) -> &Baudcomp {
        &self.baudcomp
    }
    #[doc = "0x158 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfb2p0_demcmix2(&self) -> &Demfb2p0Demcmix2 {
        &self.demfb2p0_demcmix2
    }
    #[doc = "0x15c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demfb2p2_demfb2p1(&self) -> &Demfb2p2Demfb2p1 {
        &self.demfb2p2_demfb2p1
    }
    #[doc = "0x160 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu0(&self) -> &Demdsbu0 {
        &self.demdsbu0
    }
    #[doc = "0x164 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demdsbu3_demdsbu1(&self) -> &Demdsbu3Demdsbu1 {
        &self.demdsbu3_demdsbu1
    }
    #[doc = "0x168 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac1_demphac0(&self) -> &Demphac1Demphac0 {
        &self.demphac1_demphac0
    }
    #[doc = "0x16c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac3_demphac2(&self) -> &Demphac3Demphac2 {
        &self.demphac3_demphac2
    }
    #[doc = "0x170 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac5_demphac4(&self) -> &Demphac5Demphac4 {
        &self.demphac5_demphac4
    }
    #[doc = "0x174 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac7_demphac6(&self) -> &Demphac7Demphac6 {
        &self.demphac7_demphac6
    }
    #[doc = "0x178 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demphac9_demphac8(&self) -> &Demphac9Demphac8 {
        &self.demphac9_demphac8
    }
    #[doc = "0x17c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref5_demc1beref4(&self) -> &Demc1beref5Demc1beref4 {
        &self.demc1beref5_demc1beref4
    }
    #[doc = "0x180 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1beref7_demc1beref6(&self) -> &Demc1beref7Demc1beref6 {
        &self.demc1beref7_demc1beref6
    }
    #[doc = "0x184 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be4_demc1be3(&self) -> &Demc1be4Demc1be3 {
        &self.demc1be4_demc1be3
    }
    #[doc = "0x188 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be6_demc1be5(&self) -> &Demc1be6Demc1be5 {
        &self.demc1be6_demc1be5
    }
    #[doc = "0x18c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be8_demc1be7(&self) -> &Demc1be8Demc1be7 {
        &self.demc1be8_demc1be7
    }
    #[doc = "0x190 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be10_demc1be9(&self) -> &Demc1be10Demc1be9 {
        &self.demc1be10_demc1be9
    }
    #[doc = "0x194 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be12_demc1be11(&self) -> &Demc1be12Demc1be11 {
        &self.demc1be12_demc1be11
    }
    #[doc = "0x198 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be14_demc1be13(&self) -> &Demc1be14Demc1be13 {
        &self.demc1be14_demc1be13
    }
    #[doc = "0x19c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be15(&self) -> &Demc1be15 {
        &self.demc1be15
    }
    #[doc = "0x1a4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn demc1be20(&self) -> &Demc1be20 {
        &self.demc1be20
    }
    #[doc = "0x1a8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn strb2(&self) -> &Strb2 {
        &self.strb2
    }
    #[doc = "0x1ac - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtmsk3_evt3(&self) -> &Evtmsk3Evt3 {
        &self.evtmsk3_evt3
    }
    #[doc = "0x1b0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn evtclr3(&self) -> &Evtclr3 {
        &self.evtclr3
    }
}
#[doc = "FWSRC_ENABLE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc_enable::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc_enable::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fwsrc_enable`]
module"]
#[doc(alias = "FWSRC_ENABLE")]
pub type FwsrcEnable = crate::Reg<fwsrc_enable::FwsrcEnableSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fwsrc_enable;
#[doc = "INIT (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`init::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@init`]
module"]
#[doc(alias = "INIT")]
pub type Init = crate::Reg<init::InitSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod init;
#[doc = "DEMENABLE1_DEMENABLE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demenable1_demenable0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demenable1_demenable0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demenable1_demenable0`]
module"]
#[doc(alias = "DEMENABLE1_DEMENABLE0")]
pub type Demenable1Demenable0 = crate::Reg<demenable1_demenable0::Demenable1Demenable0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demenable1_demenable0;
#[doc = "DEMINIT1_DEMINIT0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`deminit1_deminit0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@deminit1_deminit0`]
module"]
#[doc(alias = "DEMINIT1_DEMINIT0")]
pub type Deminit1Deminit0 = crate::Reg<deminit1_deminit0::Deminit1Deminit0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod deminit1_deminit0;
#[doc = "STRB1_STRB0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb1_strb0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@strb1_strb0`]
module"]
#[doc(alias = "STRB1_STRB0")]
pub type Strb1Strb0 = crate::Reg<strb1_strb0::Strb1Strb0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod strb1_strb0;
#[doc = "EVT1_EVT0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt1_evt0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt1_evt0`]
module"]
#[doc(alias = "EVT1_EVT0")]
pub type Evt1Evt0 = crate::Reg<evt1_evt0::Evt1Evt0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt1_evt0;
#[doc = "EVT2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evt2`]
module"]
#[doc(alias = "EVT2")]
pub type Evt2 = crate::Reg<evt2::Evt2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evt2;
#[doc = "EVTMSK1_EVTMSK0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk1_evtmsk0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk1_evtmsk0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk1_evtmsk0`]
module"]
#[doc(alias = "EVTMSK1_EVTMSK0")]
pub type Evtmsk1Evtmsk0 = crate::Reg<evtmsk1_evtmsk0::Evtmsk1Evtmsk0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk1_evtmsk0;
#[doc = "EVTMSK2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk2`]
module"]
#[doc(alias = "EVTMSK2")]
pub type Evtmsk2 = crate::Reg<evtmsk2::Evtmsk2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk2;
#[doc = "EVTCLR1_EVTCLR0 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr1_evtclr0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr1_evtclr0`]
module"]
#[doc(alias = "EVTCLR1_EVTCLR0")]
pub type Evtclr1Evtclr0 = crate::Reg<evtclr1_evtclr0::Evtclr1Evtclr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr1_evtclr0;
#[doc = "EVTCLR2 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr2::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr2`]
module"]
#[doc(alias = "EVTCLR2")]
pub type Evtclr2 = crate::Reg<evtclr2::Evtclr2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr2;
#[doc = "API_PDREQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`api_pdreq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`api_pdreq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@api_pdreq`]
module"]
#[doc(alias = "API_PDREQ")]
pub type ApiPdreq = crate::Reg<api_pdreq::ApiPdreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod api_pdreq;
#[doc = "CMDPAR1_CMDPAR0 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar1_cmdpar0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmdpar1_cmdpar0`]
module"]
#[doc(alias = "CMDPAR1_CMDPAR0")]
pub type Cmdpar1Cmdpar0 = crate::Reg<cmdpar1_cmdpar0::Cmdpar1Cmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cmdpar1_cmdpar0;
#[doc = "MSGBOX_CMDPAR2 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox_cmdpar2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@msgbox_cmdpar2`]
module"]
#[doc(alias = "MSGBOX_CMDPAR2")]
pub type MsgboxCmdpar2 = crate::Reg<msgbox_cmdpar2::MsgboxCmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod msgbox_cmdpar2;
#[doc = "FIFOWR_FREQ (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifowr_freq::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifowr_freq::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifowr_freq`]
module"]
#[doc(alias = "FIFOWR_FREQ")]
pub type FifowrFreq = crate::Reg<fifowr_freq::FifowrFreqSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifowr_freq;
#[doc = "FIFORD (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fiford::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fiford`]
module"]
#[doc(alias = "FIFORD")]
pub type Fiford = crate::Reg<fiford::FifordSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fiford;
#[doc = "FIFORDCTRL_FIFOWRCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifordctrl_fifowrctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifordctrl_fifowrctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifordctrl_fifowrctrl`]
module"]
#[doc(alias = "FIFORDCTRL_FIFOWRCTRL")]
pub type FifordctrlFifowrctrl = crate::Reg<fifordctrl_fifowrctrl::FifordctrlFifowrctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifordctrl_fifowrctrl;
#[doc = "FIFOSTA_PBEDATOUT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifosta_pbedatout1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifosta_pbedatout1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifosta_pbedatout1`]
module"]
#[doc(alias = "FIFOSTA_PBEDATOUT1")]
pub type FifostaPbedatout1 = crate::Reg<fifosta_pbedatout1::FifostaPbedatout1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fifosta_pbedatout1;
#[doc = "RFEDATIN0_RFEDATOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatin0_rfedatout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfedatin0_rfedatout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfedatin0_rfedatout0`]
module"]
#[doc(alias = "RFEDATIN0_RFEDATOUT0")]
pub type Rfedatin0Rfedatout0 = crate::Reg<rfedatin0_rfedatout0::Rfedatin0Rfedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfedatin0_rfedatout0;
#[doc = "RFECMDIN_RFECMDOUT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdin_rfecmdout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdin_rfecmdout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfecmdin_rfecmdout`]
module"]
#[doc(alias = "RFECMDIN_RFECMDOUT")]
pub type RfecmdinRfecmdout = crate::Reg<rfecmdin_rfecmdout::RfecmdinRfecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfecmdin_rfecmdout;
#[doc = "PBEDATIN0_PBEDATOUT0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatin0_pbedatout0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatin0_pbedatout0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbedatin0_pbedatout0`]
module"]
#[doc(alias = "PBEDATIN0_PBEDATOUT0")]
pub type Pbedatin0Pbedatout0 = crate::Reg<pbedatin0_pbedatout0::Pbedatin0Pbedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbedatin0_pbedatout0;
#[doc = "PBECMDIN_PBECMDOUT (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbecmdin_pbecmdout::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbecmdin_pbecmdout::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbecmdin_pbecmdout`]
module"]
#[doc(alias = "PBECMDIN_PBECMDOUT")]
pub type PbecmdinPbecmdout = crate::Reg<pbecmdin_pbecmdout::PbecmdinPbecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbecmdin_pbecmdout;
#[doc = "PBEEVTMUX_LQIEST (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbeevtmux_lqiest::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbeevtmux_lqiest::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbeevtmux_lqiest`]
module"]
#[doc(alias = "PBEEVTMUX_LQIEST")]
pub type PbeevtmuxLqiest = crate::Reg<pbeevtmux_lqiest::PbeevtmuxLqiestSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod pbeevtmux_lqiest;
#[doc = "SYSTIMEVTMUX1_SYSTIMEVTMUX0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimevtmux1_systimevtmux0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`systimevtmux1_systimevtmux0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systimevtmux1_systimevtmux0`]
module"]
#[doc(alias = "SYSTIMEVTMUX1_SYSTIMEVTMUX0")]
pub type Systimevtmux1Systimevtmux0 =
    crate::Reg<systimevtmux1_systimevtmux0::Systimevtmux1Systimevtmux0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod systimevtmux1_systimevtmux0;
#[doc = "MODPRECTRL_ADCDIGCONF (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modprectrl_adcdigconf::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modprectrl_adcdigconf::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modprectrl_adcdigconf`]
module"]
#[doc(alias = "MODPRECTRL_ADCDIGCONF")]
pub type ModprectrlAdcdigconf = crate::Reg<modprectrl_adcdigconf::ModprectrlAdcdigconfSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modprectrl_adcdigconf;
#[doc = "MODSYMMAP1_MODSYMMAP0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsymmap1_modsymmap0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsymmap1_modsymmap0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modsymmap1_modsymmap0`]
module"]
#[doc(alias = "MODSYMMAP1_MODSYMMAP0")]
pub type Modsymmap1Modsymmap0 = crate::Reg<modsymmap1_modsymmap0::Modsymmap1Modsymmap0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modsymmap1_modsymmap0;
#[doc = "BAUD_MODSOFTTX (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baud_modsofttx::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baud_modsofttx::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@baud_modsofttx`]
module"]
#[doc(alias = "BAUD_MODSOFTTX")]
pub type BaudModsofttx = crate::Reg<baud_modsofttx::BaudModsofttxSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod baud_modsofttx;
#[doc = "MODMAIN_BAUDPRE (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modmain_baudpre::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modmain_baudpre::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modmain_baudpre`]
module"]
#[doc(alias = "MODMAIN_BAUDPRE")]
pub type ModmainBaudpre = crate::Reg<modmain_baudpre::ModmainBaudpreSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modmain_baudpre;
#[doc = "DEMMISC1_DEMMISC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc1_demmisc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc1_demmisc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmisc1_demmisc0`]
module"]
#[doc(alias = "DEMMISC1_DEMMISC0")]
pub type Demmisc1Demmisc0 = crate::Reg<demmisc1_demmisc0::Demmisc1Demmisc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmisc1_demmisc0;
#[doc = "DEMMISC3_DEMMISC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc3_demmisc2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc3_demmisc2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmisc3_demmisc2`]
module"]
#[doc(alias = "DEMMISC3_DEMMISC2")]
pub type Demmisc3Demmisc2 = crate::Reg<demmisc3_demmisc2::Demmisc3Demmisc2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmisc3_demmisc2;
#[doc = "DEMDSBU_DEMIQMC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu_demiqmc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu_demiqmc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu_demiqmc0`]
module"]
#[doc(alias = "DEMDSBU_DEMIQMC0")]
pub type DemdsbuDemiqmc0 = crate::Reg<demdsbu_demiqmc0::DemdsbuDemiqmc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu_demiqmc0;
#[doc = "DEMFEXB0_DEMFIDC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfexb0_demfidc0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfexb0_demfidc0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfexb0_demfidc0`]
module"]
#[doc(alias = "DEMFEXB0_DEMFIDC0")]
pub type Demfexb0Demfidc0 = crate::Reg<demfexb0_demfidc0::Demfexb0Demfidc0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfexb0_demfidc0;
#[doc = "DEMMAFI0_DEMFIFE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi0_demfife0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi0_demfife0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafi0_demfife0`]
module"]
#[doc(alias = "DEMMAFI0_DEMFIFE0")]
pub type Demmafi0Demfife0 = crate::Reg<demmafi0_demfife0::Demmafi0Demfife0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafi0_demfife0;
#[doc = "DEMMAFI2_DEMMAFI1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi2_demmafi1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi2_demmafi1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafi2_demmafi1`]
module"]
#[doc(alias = "DEMMAFI2_DEMMAFI1")]
pub type Demmafi2Demmafi1 = crate::Reg<demmafi2_demmafi1::Demmafi2Demmafi1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafi2_demmafi1;
#[doc = "DEMC1BE1_DEMC1BE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be1_demc1be0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be1_demc1be0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be1_demc1be0`]
module"]
#[doc(alias = "DEMC1BE1_DEMC1BE0")]
pub type Demc1be1Demc1be0 = crate::Reg<demc1be1_demc1be0::Demc1be1Demc1be0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be1_demc1be0;
#[doc = "SPARE0_DEMC1BE2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare0_demc1be2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare0_demc1be2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare0_demc1be2`]
module"]
#[doc(alias = "SPARE0_DEMC1BE2")]
pub type Spare0Demc1be2 = crate::Reg<spare0_demc1be2::Spare0Demc1be2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare0_demc1be2;
#[doc = "SPARE2_SPARE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare2_spare1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare2_spare1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spare2_spare1`]
module"]
#[doc(alias = "SPARE2_SPARE1")]
pub type Spare2Spare1 = crate::Reg<spare2_spare1::Spare2Spare1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod spare2_spare1;
#[doc = "DEMSWQU0_SPARE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswqu0_spare3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswqu0_spare3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demswqu0_spare3`]
module"]
#[doc(alias = "DEMSWQU0_SPARE3")]
pub type Demswqu0Spare3 = crate::Reg<demswqu0_spare3::Demswqu0Spare3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demswqu0_spare3;
#[doc = "DEMC1BEREF1_DEMC1BEREF0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref1_demc1beref0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref1_demc1beref0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref1_demc1beref0`]
module"]
#[doc(alias = "DEMC1BEREF1_DEMC1BEREF0")]
pub type Demc1beref1Demc1beref0 = crate::Reg<demc1beref1_demc1beref0::Demc1beref1Demc1beref0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref1_demc1beref0;
#[doc = "DEMC1BEREF3_DEMC1BEREF2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref3_demc1beref2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref3_demc1beref2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref3_demc1beref2`]
module"]
#[doc(alias = "DEMC1BEREF3_DEMC1BEREF2")]
pub type Demc1beref3Demc1beref2 = crate::Reg<demc1beref3_demc1beref2::Demc1beref3Demc1beref2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref3_demc1beref2;
#[doc = "MODPREAMBLE_MODCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modpreamble_modctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modpreamble_modctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modpreamble_modctrl`]
module"]
#[doc(alias = "MODPREAMBLE_MODCTRL")]
pub type ModpreambleModctrl = crate::Reg<modpreamble_modctrl::ModpreambleModctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod modpreamble_modctrl;
#[doc = "DEMFRAC1_DEMFRAC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac1_demfrac0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac1_demfrac0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfrac1_demfrac0`]
module"]
#[doc(alias = "DEMFRAC1_DEMFRAC0")]
pub type Demfrac1Demfrac0 = crate::Reg<demfrac1_demfrac0::Demfrac1Demfrac0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfrac1_demfrac0;
#[doc = "DEMFRAC3_DEMFRAC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac3_demfrac2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac3_demfrac2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfrac3_demfrac2`]
module"]
#[doc(alias = "DEMFRAC3_DEMFRAC2")]
pub type Demfrac3Demfrac2 = crate::Reg<demfrac3_demfrac2::Demfrac3Demfrac2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfrac3_demfrac2;
#[doc = "DEMCODC2_DEMCODC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc2_demcodc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc2_demcodc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcodc2_demcodc1`]
module"]
#[doc(alias = "DEMCODC2_DEMCODC1")]
pub type Demcodc2Demcodc1 = crate::Reg<demcodc2_demcodc1::Demcodc2Demcodc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcodc2_demcodc1;
#[doc = "DEMFIDC2_DEMFIDC1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc2_demfidc1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc2_demfidc1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfidc2_demfidc1`]
module"]
#[doc(alias = "DEMFIDC2_DEMFIDC1")]
pub type Demfidc2Demfidc1 = crate::Reg<demfidc2_demfidc1::Demfidc2Demfidc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfidc2_demfidc1;
#[doc = "DEMMAFC0_DEMFIFE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafc0_demfife1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafc0_demfife1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demmafc0_demfife1`]
module"]
#[doc(alias = "DEMMAFC0_DEMFIFE1")]
pub type Demmafc0Demfife1 = crate::Reg<demmafc0_demfife1::Demmafc0Demfife1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demmafc0_demfife1;
#[doc = "DEMSWIMBAL_DEMMAFI4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswimbal_demmafi4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswimbal_demmafi4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demswimbal_demmafi4`]
module"]
#[doc(alias = "DEMSWIMBAL_DEMMAFI4")]
pub type DemswimbalDemmafi4 = crate::Reg<demswimbal_demmafi4::DemswimbalDemmafi4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demswimbal_demmafi4;
#[doc = "DEMDEBUG_DEMSOFTPDIFF (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdebug_demsoftpdiff::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdebug_demsoftpdiff::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdebug_demsoftpdiff`]
module"]
#[doc(alias = "DEMDEBUG_DEMSOFTPDIFF")]
pub type DemdebugDemsoftpdiff = crate::Reg<demdebug_demsoftpdiff::DemdebugDemsoftpdiffSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdebug_demsoftpdiff;
#[doc = "VITCOMPUTE_VITCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitcompute_vitctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitcompute_vitctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitcompute_vitctrl`]
module"]
#[doc(alias = "VITCOMPUTE_VITCTRL")]
pub type VitcomputeVitctrl = crate::Reg<vitcompute_vitctrl::VitcomputeVitctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitcompute_vitctrl;
#[doc = "VITSTATE_VITAPMRDBACK (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitstate_vitapmrdback::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitstate_vitapmrdback`]
module"]
#[doc(alias = "VITSTATE_VITAPMRDBACK")]
pub type VitstateVitapmrdback = crate::Reg<vitstate_vitapmrdback::VitstateVitapmrdbackSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitstate_vitapmrdback;
#[doc = "VITBRMETRIC32_VITBRMETRIC10 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric32_vitbrmetric10::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric32_vitbrmetric10::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitbrmetric32_vitbrmetric10`]
module"]
#[doc(alias = "VITBRMETRIC32_VITBRMETRIC10")]
pub type Vitbrmetric32Vitbrmetric10 =
    crate::Reg<vitbrmetric32_vitbrmetric10::Vitbrmetric32Vitbrmetric10Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitbrmetric32_vitbrmetric10;
#[doc = "VITBRMETRIC76_VITBRMETRIC54 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric76_vitbrmetric54::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric76_vitbrmetric54::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vitbrmetric76_vitbrmetric54`]
module"]
#[doc(alias = "VITBRMETRIC76_VITBRMETRIC54")]
pub type Vitbrmetric76Vitbrmetric54 =
    crate::Reg<vitbrmetric76_vitbrmetric54::Vitbrmetric76Vitbrmetric54Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod vitbrmetric76_vitbrmetric54;
#[doc = "DEMD2XB0_DEMDSXB0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demd2xb0_demdsxb0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demd2xb0_demdsxb0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demd2xb0_demdsxb0`]
module"]
#[doc(alias = "DEMD2XB0_DEMDSXB0")]
pub type Demd2xb0Demdsxb0 = crate::Reg<demd2xb0_demdsxb0::Demd2xb0Demdsxb0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demd2xb0_demdsxb0;
#[doc = "TIMCTL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timctl`]
module"]
#[doc(alias = "TIMCTL")]
pub type Timctl = crate::Reg<timctl::TimctlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod timctl;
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
#[doc = "COUNT1IN_TIMEBASE (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`count1in_timebase::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@count1in_timebase`]
module"]
#[doc(alias = "COUNT1IN_TIMEBASE")]
pub type Count1inTimebase = crate::Reg<count1in_timebase::Count1inTimebaseSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod count1in_timebase;
#[doc = "COUNT1RES (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`count1res::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@count1res`]
module"]
#[doc(alias = "COUNT1RES")]
pub type Count1res = crate::Reg<count1res::Count1resSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod count1res;
#[doc = "BRMACC2_BRMACC1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`brmacc2_brmacc1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@brmacc2_brmacc1`]
module"]
#[doc(alias = "BRMACC2_BRMACC1")]
pub type Brmacc2Brmacc1 = crate::Reg<brmacc2_brmacc1::Brmacc2Brmacc1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod brmacc2_brmacc1;
#[doc = "MCETRCSTAT_MCETRCCTRL (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrcstat_mcetrcctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrcstat_mcetrcctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrcstat_mcetrcctrl`]
module"]
#[doc(alias = "MCETRCSTAT_MCETRCCTRL")]
pub type McetrcstatMcetrcctrl = crate::Reg<mcetrcstat_mcetrcctrl::McetrcstatMcetrcctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrcstat_mcetrcctrl;
#[doc = "MCETRCPAR0_MCETRCCMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrcpar0_mcetrccmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrcpar0_mcetrccmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcetrcpar0_mcetrccmd`]
module"]
#[doc(alias = "MCETRCPAR0_MCETRCCMD")]
pub type Mcetrcpar0Mcetrccmd = crate::Reg<mcetrcpar0_mcetrccmd::Mcetrcpar0McetrccmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod mcetrcpar0_mcetrccmd;
#[doc = "RDCAPT0_MCETRCPAR1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdcapt0_mcetrcpar1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdcapt0_mcetrcpar1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdcapt0_mcetrcpar1`]
module"]
#[doc(alias = "RDCAPT0_MCETRCPAR1")]
pub type Rdcapt0Mcetrcpar1 = crate::Reg<rdcapt0_mcetrcpar1::Rdcapt0Mcetrcpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rdcapt0_mcetrcpar1;
#[doc = "FECAPT0_RDCAPT1 (w) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fecapt0_rdcapt1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fecapt0_rdcapt1`]
module"]
#[doc(alias = "FECAPT0_RDCAPT1")]
pub type Fecapt0Rdcapt1 = crate::Reg<fecapt0_rdcapt1::Fecapt0Rdcapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod fecapt0_rdcapt1;
#[doc = "DSCAPT0_FECAPT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt0_fecapt1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt0_fecapt1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dscapt0_fecapt1`]
module"]
#[doc(alias = "DSCAPT0_FECAPT1")]
pub type Dscapt0Fecapt1 = crate::Reg<dscapt0_fecapt1::Dscapt0Fecapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dscapt0_fecapt1;
#[doc = "DSCAPT2_DSCAPT1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt2_dscapt1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt2_dscapt1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dscapt2_dscapt1`]
module"]
#[doc(alias = "DSCAPT2_DSCAPT1")]
pub type Dscapt2Dscapt1 = crate::Reg<dscapt2_dscapt1::Dscapt2Dscapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod dscapt2_dscapt1;
#[doc = "DEMSWQU1_DSCAPT3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswqu1_dscapt3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswqu1_dscapt3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demswqu1_dscapt3`]
module"]
#[doc(alias = "DEMSWQU1_DSCAPT3")]
pub type Demswqu1Dscapt3 = crate::Reg<demswqu1_dscapt3::Demswqu1Dscapt3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demswqu1_dscapt3;
#[doc = "GPOCTRL1_GPOCTRL0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl1_gpoctrl0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl1_gpoctrl0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpoctrl1_gpoctrl0`]
module"]
#[doc(alias = "GPOCTRL1_GPOCTRL0")]
pub type Gpoctrl1Gpoctrl0 = crate::Reg<gpoctrl1_gpoctrl0::Gpoctrl1Gpoctrl0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod gpoctrl1_gpoctrl0;
#[doc = "RFEMAXRSSI_RFERSSI (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfemaxrssi_rferssi::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfemaxrssi_rferssi`]
module"]
#[doc(alias = "RFEMAXRSSI_RFERSSI")]
pub type RfemaxrssiRferssi = crate::Reg<rfemaxrssi_rferssi::RfemaxrssiRferssiSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod rfemaxrssi_rferssi;
#[doc = "SYNC0_RFEDBGAIN (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync0_rfedbgain::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sync0_rfedbgain`]
module"]
#[doc(alias = "SYNC0_RFEDBGAIN")]
pub type Sync0Rfedbgain = crate::Reg<sync0_rfedbgain::Sync0RfedbgainSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sync0_rfedbgain;
#[doc = "SYNC2_SYNC1 (r) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync2_sync1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sync2_sync1`]
module"]
#[doc(alias = "SYNC2_SYNC1")]
pub type Sync2Sync1 = crate::Reg<sync2_sync1::Sync2Sync1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod sync2_sync1;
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
#[doc = "DEMCODC0_DEMDSBU2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc0_demdsbu2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc0_demdsbu2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcodc0_demdsbu2`]
module"]
#[doc(alias = "DEMCODC0_DEMDSBU2")]
pub type Demcodc0Demdsbu2 = crate::Reg<demcodc0_demdsbu2::Demcodc0Demdsbu2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcodc0_demdsbu2;
#[doc = "DEMHDIS0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demhdis0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demhdis0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demhdis0`]
module"]
#[doc(alias = "DEMHDIS0")]
pub type Demhdis0 = crate::Reg<demhdis0::Demhdis0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demhdis0;
#[doc = "DEMCOHR1_DEMCOHR0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr1_demcohr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr1_demcohr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr1_demcohr0`]
module"]
#[doc(alias = "DEMCOHR1_DEMCOHR0")]
pub type Demcohr1Demcohr0 = crate::Reg<demcohr1_demcohr0::Demcohr1Demcohr0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr1_demcohr0;
#[doc = "DEMCOHR3_DEMCOHR2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr3_demcohr2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr3_demcohr2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr3_demcohr2`]
module"]
#[doc(alias = "DEMCOHR3_DEMCOHR2")]
pub type Demcohr3Demcohr2 = crate::Reg<demcohr3_demcohr2::Demcohr3Demcohr2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr3_demcohr2;
#[doc = "DEMCOHR5_DEMCOHR4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr5_demcohr4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr5_demcohr4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr5_demcohr4`]
module"]
#[doc(alias = "DEMCOHR5_DEMCOHR4")]
pub type Demcohr5Demcohr4 = crate::Reg<demcohr5_demcohr4::Demcohr5Demcohr4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr5_demcohr4;
#[doc = "DEMCOHR7_DEMCOHR6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr7_demcohr6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr7_demcohr6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr7_demcohr6`]
module"]
#[doc(alias = "DEMCOHR7_DEMCOHR6")]
pub type Demcohr7Demcohr6 = crate::Reg<demcohr7_demcohr6::Demcohr7Demcohr6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr7_demcohr6;
#[doc = "DEMCOHR9_DEMCOHR8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcohr9_demcohr8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcohr9_demcohr8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demcohr9_demcohr8`]
module"]
#[doc(alias = "DEMCOHR9_DEMCOHR8")]
pub type Demcohr9Demcohr8 = crate::Reg<demcohr9_demcohr8::Demcohr9Demcohr8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demcohr9_demcohr8;
#[doc = "BAUDCOMP (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baudcomp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baudcomp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@baudcomp`]
module"]
#[doc(alias = "BAUDCOMP")]
pub type Baudcomp = crate::Reg<baudcomp::BaudcompSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod baudcomp;
#[doc = "DEMFB2P0_DEMCMIX2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfb2p0_demcmix2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfb2p0_demcmix2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfb2p0_demcmix2`]
module"]
#[doc(alias = "DEMFB2P0_DEMCMIX2")]
pub type Demfb2p0Demcmix2 = crate::Reg<demfb2p0_demcmix2::Demfb2p0Demcmix2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfb2p0_demcmix2;
#[doc = "DEMFB2P2_DEMFB2P1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfb2p2_demfb2p1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfb2p2_demfb2p1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demfb2p2_demfb2p1`]
module"]
#[doc(alias = "DEMFB2P2_DEMFB2P1")]
pub type Demfb2p2Demfb2p1 = crate::Reg<demfb2p2_demfb2p1::Demfb2p2Demfb2p1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demfb2p2_demfb2p1;
#[doc = "DEMDSBU0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu0`]
module"]
#[doc(alias = "DEMDSBU0")]
pub type Demdsbu0 = crate::Reg<demdsbu0::Demdsbu0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu0;
#[doc = "DEMDSBU3_DEMDSBU1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu3_demdsbu1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu3_demdsbu1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demdsbu3_demdsbu1`]
module"]
#[doc(alias = "DEMDSBU3_DEMDSBU1")]
pub type Demdsbu3Demdsbu1 = crate::Reg<demdsbu3_demdsbu1::Demdsbu3Demdsbu1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demdsbu3_demdsbu1;
#[doc = "DEMPHAC1_DEMPHAC0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac1_demphac0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac1_demphac0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac1_demphac0`]
module"]
#[doc(alias = "DEMPHAC1_DEMPHAC0")]
pub type Demphac1Demphac0 = crate::Reg<demphac1_demphac0::Demphac1Demphac0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac1_demphac0;
#[doc = "DEMPHAC3_DEMPHAC2 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac3_demphac2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac3_demphac2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac3_demphac2`]
module"]
#[doc(alias = "DEMPHAC3_DEMPHAC2")]
pub type Demphac3Demphac2 = crate::Reg<demphac3_demphac2::Demphac3Demphac2Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac3_demphac2;
#[doc = "DEMPHAC5_DEMPHAC4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac5_demphac4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac5_demphac4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac5_demphac4`]
module"]
#[doc(alias = "DEMPHAC5_DEMPHAC4")]
pub type Demphac5Demphac4 = crate::Reg<demphac5_demphac4::Demphac5Demphac4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac5_demphac4;
#[doc = "DEMPHAC7_DEMPHAC6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac7_demphac6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac7_demphac6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac7_demphac6`]
module"]
#[doc(alias = "DEMPHAC7_DEMPHAC6")]
pub type Demphac7Demphac6 = crate::Reg<demphac7_demphac6::Demphac7Demphac6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac7_demphac6;
#[doc = "DEMPHAC9_DEMPHAC8 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac9_demphac8::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac9_demphac8::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demphac9_demphac8`]
module"]
#[doc(alias = "DEMPHAC9_DEMPHAC8")]
pub type Demphac9Demphac8 = crate::Reg<demphac9_demphac8::Demphac9Demphac8Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demphac9_demphac8;
#[doc = "DEMC1BEREF5_DEMC1BEREF4 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref5_demc1beref4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref5_demc1beref4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref5_demc1beref4`]
module"]
#[doc(alias = "DEMC1BEREF5_DEMC1BEREF4")]
pub type Demc1beref5Demc1beref4 = crate::Reg<demc1beref5_demc1beref4::Demc1beref5Demc1beref4Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref5_demc1beref4;
#[doc = "DEMC1BEREF7_DEMC1BEREF6 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref7_demc1beref6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref7_demc1beref6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1beref7_demc1beref6`]
module"]
#[doc(alias = "DEMC1BEREF7_DEMC1BEREF6")]
pub type Demc1beref7Demc1beref6 = crate::Reg<demc1beref7_demc1beref6::Demc1beref7Demc1beref6Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1beref7_demc1beref6;
#[doc = "DEMC1BE4_DEMC1BE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be4_demc1be3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be4_demc1be3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be4_demc1be3`]
module"]
#[doc(alias = "DEMC1BE4_DEMC1BE3")]
pub type Demc1be4Demc1be3 = crate::Reg<demc1be4_demc1be3::Demc1be4Demc1be3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be4_demc1be3;
#[doc = "DEMC1BE6_DEMC1BE5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be6_demc1be5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be6_demc1be5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be6_demc1be5`]
module"]
#[doc(alias = "DEMC1BE6_DEMC1BE5")]
pub type Demc1be6Demc1be5 = crate::Reg<demc1be6_demc1be5::Demc1be6Demc1be5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be6_demc1be5;
#[doc = "DEMC1BE8_DEMC1BE7 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be8_demc1be7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be8_demc1be7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be8_demc1be7`]
module"]
#[doc(alias = "DEMC1BE8_DEMC1BE7")]
pub type Demc1be8Demc1be7 = crate::Reg<demc1be8_demc1be7::Demc1be8Demc1be7Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be8_demc1be7;
#[doc = "DEMC1BE10_DEMC1BE9 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be10_demc1be9::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be10_demc1be9::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be10_demc1be9`]
module"]
#[doc(alias = "DEMC1BE10_DEMC1BE9")]
pub type Demc1be10Demc1be9 = crate::Reg<demc1be10_demc1be9::Demc1be10Demc1be9Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be10_demc1be9;
#[doc = "DEMC1BE12_DEMC1BE11 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be12_demc1be11::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be12_demc1be11::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be12_demc1be11`]
module"]
#[doc(alias = "DEMC1BE12_DEMC1BE11")]
pub type Demc1be12Demc1be11 = crate::Reg<demc1be12_demc1be11::Demc1be12Demc1be11Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be12_demc1be11;
#[doc = "DEMC1BE14_DEMC1BE13 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be14_demc1be13::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be14_demc1be13::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@demc1be14_demc1be13`]
module"]
#[doc(alias = "DEMC1BE14_DEMC1BE13")]
pub type Demc1be14Demc1be13 = crate::Reg<demc1be14_demc1be13::Demc1be14Demc1be13Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod demc1be14_demc1be13;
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
#[doc = "EVTMSK3_EVT3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk3_evt3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk3_evt3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtmsk3_evt3`]
module"]
#[doc(alias = "EVTMSK3_EVT3")]
pub type Evtmsk3Evt3 = crate::Reg<evtmsk3_evt3::Evtmsk3Evt3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtmsk3_evt3;
#[doc = "EVTCLR3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtclr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@evtclr3`]
module"]
#[doc(alias = "EVTCLR3")]
pub type Evtclr3 = crate::Reg<evtclr3::Evtclr3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod evtclr3;
