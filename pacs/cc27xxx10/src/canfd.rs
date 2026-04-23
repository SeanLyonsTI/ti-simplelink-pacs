#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    mcan_crel: McanCrel,
    mcan_endn: McanEndn,
    _reserved2: [u8; 0x04],
    mcan_dbtp: McanDbtp,
    mcan_test: McanTest,
    mcan_rwd: McanRwd,
    mcan_cccr: McanCccr,
    mcan_nbtp: McanNbtp,
    mcan_tscc: McanTscc,
    mcan_tscv: McanTscv,
    mcan_tocc: McanTocc,
    mcan_tocv: McanTocv,
    _reserved11: [u8; 0x10],
    mcan_ecr: McanEcr,
    mcan_psr: McanPsr,
    mcan_tdcr: McanTdcr,
    _reserved14: [u8; 0x04],
    mcan_ir: McanIr,
    mcan_ie: McanIe,
    mcan_ils: McanIls,
    mcan_ile: McanIle,
    _reserved18: [u8; 0x20],
    mcan_gfc: McanGfc,
    mcan_sidfc: McanSidfc,
    mcan_xidfc: McanXidfc,
    _reserved21: [u8; 0x04],
    mcan_xidam: McanXidam,
    mcan_hpms: McanHpms,
    mcan_ndat1: McanNdat1,
    mcan_ndat2: McanNdat2,
    mcan_rxf0c: McanRxf0c,
    mcan_rxf0s: McanRxf0s,
    mcan_rxf0a: McanRxf0a,
    mcan_rxbc: McanRxbc,
    mcan_rxf1c: McanRxf1c,
    mcan_rxf1s: McanRxf1s,
    mcan_rxf1a: McanRxf1a,
    mcan_rxesc: McanRxesc,
    mcan_txbc: McanTxbc,
    mcan_txfqs: McanTxfqs,
    mcan_txesc: McanTxesc,
    mcan_txbrp: McanTxbrp,
    mcan_txbar: McanTxbar,
    mcan_txbcr: McanTxbcr,
    mcan_txbto: McanTxbto,
    mcan_txbcf: McanTxbcf,
    mcan_txbtie: McanTxbtie,
    mcan_txbcie: McanTxbcie,
    _reserved43: [u8; 0x08],
    mcan_txefc: McanTxefc,
    mcan_txefs: McanTxefs,
    mcan_txefa: McanTxefa,
    _reserved46: [u8; 0x0104],
    mcanss_pid: McanssPid,
    mcanss_ctrl: McanssCtrl,
    mcanss_stat: McanssStat,
    mcanss_ics: McanssIcs,
    mcanss_irs: McanssIrs,
    mcanss_iecs: McanssIecs,
    mcanss_ie: McanssIe,
    mcanss_ies: McanssIes,
    mcanss_eoi: McanssEoi,
    mcanss_ext_ts_prescaler: McanssExtTsPrescaler,
    mcanss_ext_ts_unserviced_intr_cntr: McanssExtTsUnservicedIntrCntr,
    _reserved57: [u8; 0x01d4],
    mcanerr_rev: McanerrRev,
    _reserved58: [u8; 0x04],
    mcanerr_vector: McanerrVector,
    mcanerr_stat: McanerrStat,
    mcanerr_wrap_rev: McanerrWrapRev,
    mcanerr_ctrl: McanerrCtrl,
    mcanerr_err_ctrl1: McanerrErrCtrl1,
    mcanerr_err_ctrl2: McanerrErrCtrl2,
    mcanerr_err_stat1: McanerrErrStat1,
    mcanerr_err_stat2: McanerrErrStat2,
    mcanerr_err_stat3: McanerrErrStat3,
    _reserved67: [u8; 0x10],
    mcanerr_sec_eoi: McanerrSecEoi,
    mcanerr_sec_status: McanerrSecStatus,
    _reserved69: [u8; 0x3c],
    mcanerr_sec_enable_set: McanerrSecEnableSet,
    _reserved70: [u8; 0x3c],
    mcanerr_sec_enable_clr: McanerrSecEnableClr,
    _reserved71: [u8; 0x78],
    mcanerr_ded_eoi: McanerrDedEoi,
    mcanerr_ded_status: McanerrDedStatus,
    _reserved73: [u8; 0x3c],
    mcanerr_ded_enable_set: McanerrDedEnableSet,
    _reserved74: [u8; 0x3c],
    mcanerr_ded_enable_clr: McanerrDedEnableClr,
    _reserved75: [u8; 0x3c],
    mcanerr_aggr_enable_set: McanerrAggrEnableSet,
    mcanerr_aggr_enable_clr: McanerrAggrEnableClr,
    mcanerr_aggr_status_set: McanerrAggrStatusSet,
    mcanerr_aggr_status_clr: McanerrAggrStatusClr,
    _reserved79: [u8; 0x01f0],
    desc: Desc,
    _reserved80: [u8; 0x40],
    imask0: Imask0,
    ris0: Ris0,
    mis0: Mis0,
    iset0: Iset0,
    iclr0: Iclr0,
    _reserved85: [u8; 0x0c],
    dtb: Dtb,
    imask1: Imask1,
    ris1: Ris1,
    mis1: Mis1,
    iset1: Iset1,
    iclr1: Iclr1,
    _reserved91: [u8; 0x88],
    mcanss_clkdiv: McanssClkdiv,
    mcanss_clkctl: McanssClkctl,
    mcanss_clksts: McanssClksts,
    _reserved94: [u8; 0x14],
    mcanss_dma0_ctl: McanssDma0Ctl,
    _reserved95: [u8; 0x04],
    mcanss_dma1_ctl: McanssDma1Ctl,
    _reserved96: [u8; 0x08],
    rxdma_tto_fe0_ba: RxdmaTtoFe0Ba,
    _reserved97: [u8; 0x0c],
    rxdma_tto_fe1_ba: RxdmaTtoFe1Ba,
    _reserved98: [u8; 0x04],
    rxdma_tto_ndat1: RxdmaTtoNdat1,
}
impl RegisterBlock {
    #[doc = "0x00 - MCAN Core Release Register"]
    #[inline(always)]
    pub const fn mcan_crel(&self) -> &McanCrel {
        &self.mcan_crel
    }
    #[doc = "0x04 - MCAN Endian Register"]
    #[inline(always)]
    pub const fn mcan_endn(&self) -> &McanEndn {
        &self.mcan_endn
    }
    #[doc = "0x0c - This register is only writable if bits CCCR.CCE and CCCR.INIT are set. The CAN bit time may be programed in the range of 4 to 49 time quanta. The CAN time quantum may be programmed in the range of 1 to 32 m_can_cclk periods. tq = (DBRP + 1) mtq. DTSEG1 is the sum of Prop_Seg and Phase_Seg1. DTSEG2 is Phase_Seg2. Therefore the length of the bit time is (programmed values) (DTSEG1 + DTSEG2 + 3) tq or (functional values) (Sync_Seg + Prop_Seg + Phase_Seg1 + Phase_Seg2) tq. The Information Processing Time (IPT) is zero, meaning the data for the next bit is available at the first clock edge after the sample point."]
    #[inline(always)]
    pub const fn mcan_dbtp(&self) -> &McanDbtp {
        &self.mcan_dbtp
    }
    #[doc = "0x10 - Write access to the Test Register has to be enabled by setting bit CCCR.TEST to '1'. All Test Register functions are set to their reset values when bit CCCR.TEST is reset. Loop Back Mode and software control of the internal CAN TX pin are hardware test modes. Programming of TX ? \"00\" may disturb the message transfer on the CAN bus."]
    #[inline(always)]
    pub const fn mcan_test(&self) -> &McanTest {
        &self.mcan_test
    }
    #[doc = "0x14 - MCAN RAM Watchdog"]
    #[inline(always)]
    pub const fn mcan_rwd(&self) -> &McanRwd {
        &self.mcan_rwd
    }
    #[doc = "0x18 - MCAN CC Control Register"]
    #[inline(always)]
    pub const fn mcan_cccr(&self) -> &McanCccr {
        &self.mcan_cccr
    }
    #[doc = "0x1c - This register is only writable if bits CCCR.CCE and CCCR.INIT are set. The CAN bit time may be programed in the range of 4 to 385 time quanta. The CAN time quantum may be programmed in the range of 1 to 512 m_can_cclk periods. tq = (NBRP + 1) mtq. NTSEG1 is the sum of Prop_Seg and Phase_Seg1. NTSEG2 is Phase_Seg2. Therefore the length of the bit time is (programmed values) (NTSEG1 + NTSEG2 + 3) tq or (functional values) (Sync_Seg + Prop_Seg + Phase_Seg1 + Phase_Seg2) tq. The Information Processing Time (IPT) is zero, meaning the data for the next bit is available at the first clock edge after the sample point. Note: With a CAN clock of 8 MHz, the reset value of 0x06000A03 configures the MCAN for a bit rate of 500 kBit/s."]
    #[inline(always)]
    pub const fn mcan_nbtp(&self) -> &McanNbtp {
        &self.mcan_nbtp
    }
    #[doc = "0x20 - MCAN Timestamp Counter Configuration"]
    #[inline(always)]
    pub const fn mcan_tscc(&self) -> &McanTscc {
        &self.mcan_tscc
    }
    #[doc = "0x24 - MCAN Timestamp Counter Value"]
    #[inline(always)]
    pub const fn mcan_tscv(&self) -> &McanTscv {
        &self.mcan_tscv
    }
    #[doc = "0x28 - MCAN Timeout Counter Configuration"]
    #[inline(always)]
    pub const fn mcan_tocc(&self) -> &McanTocc {
        &self.mcan_tocc
    }
    #[doc = "0x2c - MCAN Timeout Counter Value"]
    #[inline(always)]
    pub const fn mcan_tocv(&self) -> &McanTocv {
        &self.mcan_tocv
    }
    #[doc = "0x40 - MCAN Error Counter Register"]
    #[inline(always)]
    pub const fn mcan_ecr(&self) -> &McanEcr {
        &self.mcan_ecr
    }
    #[doc = "0x44 - MCAN Protocol Status Register"]
    #[inline(always)]
    pub const fn mcan_psr(&self) -> &McanPsr {
        &self.mcan_psr
    }
    #[doc = "0x48 - MCAN Transmitter Delay Compensation Register"]
    #[inline(always)]
    pub const fn mcan_tdcr(&self) -> &McanTdcr {
        &self.mcan_tdcr
    }
    #[doc = "0x50 - The flags are set when one of the listed conditions is detected (edge-sensitive). The flags remain set until the Host clears them. Aflag is cleared by writing a '1' to the corresponding bit position. Writing a '0' has no effect. Ahard reset will clear the register. The configuration of IE controls whether an interrupt is generated. The configuration of ILS controls on which interrupt line an interrupt is signalled."]
    #[inline(always)]
    pub const fn mcan_ir(&self) -> &McanIr {
        &self.mcan_ir
    }
    #[doc = "0x54 - MCAN Interrupt Enable"]
    #[inline(always)]
    pub const fn mcan_ie(&self) -> &McanIe {
        &self.mcan_ie
    }
    #[doc = "0x58 - The Interrupt Line Select register assigns an interrupt generated by a specific interrupt flag from the Interrupt Register to one of the two module interrupt lines. For interrupt generation the respective interrupt line has to be enabled via ILE.EINT0 and ILE.EINT1."]
    #[inline(always)]
    pub const fn mcan_ils(&self) -> &McanIls {
        &self.mcan_ils
    }
    #[doc = "0x5c - MCAN Interrupt Line Enable"]
    #[inline(always)]
    pub const fn mcan_ile(&self) -> &McanIle {
        &self.mcan_ile
    }
    #[doc = "0x80 - MCAN Global Filter Configuration"]
    #[inline(always)]
    pub const fn mcan_gfc(&self) -> &McanGfc {
        &self.mcan_gfc
    }
    #[doc = "0x84 - MCAN Standard ID Filter Configuration"]
    #[inline(always)]
    pub const fn mcan_sidfc(&self) -> &McanSidfc {
        &self.mcan_sidfc
    }
    #[doc = "0x88 - MCAN Extended ID Filter Configuration"]
    #[inline(always)]
    pub const fn mcan_xidfc(&self) -> &McanXidfc {
        &self.mcan_xidfc
    }
    #[doc = "0x90 - MCAN Extended ID and Mask"]
    #[inline(always)]
    pub const fn mcan_xidam(&self) -> &McanXidam {
        &self.mcan_xidam
    }
    #[doc = "0x94 - This register is updated every time a Message ID filter element configured to generate a priority event matches. This can be used to monitor the status of incoming high priority messages and to enable fast access to these messages."]
    #[inline(always)]
    pub const fn mcan_hpms(&self) -> &McanHpms {
        &self.mcan_hpms
    }
    #[doc = "0x98 - MCAN New Data 1"]
    #[inline(always)]
    pub const fn mcan_ndat1(&self) -> &McanNdat1 {
        &self.mcan_ndat1
    }
    #[doc = "0x9c - MCAN New Data 2"]
    #[inline(always)]
    pub const fn mcan_ndat2(&self) -> &McanNdat2 {
        &self.mcan_ndat2
    }
    #[doc = "0xa0 - MCAN Rx FIFO 0 Configuration"]
    #[inline(always)]
    pub const fn mcan_rxf0c(&self) -> &McanRxf0c {
        &self.mcan_rxf0c
    }
    #[doc = "0xa4 - MCAN Rx FIFO 0 Status"]
    #[inline(always)]
    pub const fn mcan_rxf0s(&self) -> &McanRxf0s {
        &self.mcan_rxf0s
    }
    #[doc = "0xa8 - MCAN Rx FIFO 0 Acknowledge"]
    #[inline(always)]
    pub const fn mcan_rxf0a(&self) -> &McanRxf0a {
        &self.mcan_rxf0a
    }
    #[doc = "0xac - MCAN Rx Buffer Configuration"]
    #[inline(always)]
    pub const fn mcan_rxbc(&self) -> &McanRxbc {
        &self.mcan_rxbc
    }
    #[doc = "0xb0 - MCAN Rx FIFO 1 Configuration"]
    #[inline(always)]
    pub const fn mcan_rxf1c(&self) -> &McanRxf1c {
        &self.mcan_rxf1c
    }
    #[doc = "0xb4 - MCAN Rx FIFO 1 Status"]
    #[inline(always)]
    pub const fn mcan_rxf1s(&self) -> &McanRxf1s {
        &self.mcan_rxf1s
    }
    #[doc = "0xb8 - MCAN Rx FIFO 1 Acknowledge"]
    #[inline(always)]
    pub const fn mcan_rxf1a(&self) -> &McanRxf1a {
        &self.mcan_rxf1a
    }
    #[doc = "0xbc - Configures the number of data bytes belonging to an Rx Buffer / Rx FIFO element. Data field sizes $gt;8 bytes are intended for CAN FD operation only."]
    #[inline(always)]
    pub const fn mcan_rxesc(&self) -> &McanRxesc {
        &self.mcan_rxesc
    }
    #[doc = "0xc0 - MCAN Tx Buffer Configuration"]
    #[inline(always)]
    pub const fn mcan_txbc(&self) -> &McanTxbc {
        &self.mcan_txbc
    }
    #[doc = "0xc4 - The Tx FIFO/Queue status is related to the pending Tx requests listed in register TXBRP. Therefore the effect of Add/Cancellation requests may be delayed due to a running Tx scan (TXBRP not yet updated)."]
    #[inline(always)]
    pub const fn mcan_txfqs(&self) -> &McanTxfqs {
        &self.mcan_txfqs
    }
    #[doc = "0xc8 - Configures the number of data bytes belonging to a Tx Buffer element. Data field sizes $gt; 8 bytes are intended for CAN FD operation only."]
    #[inline(always)]
    pub const fn mcan_txesc(&self) -> &McanTxesc {
        &self.mcan_txesc
    }
    #[doc = "0xcc - MCAN Tx Buffer Request Pending"]
    #[inline(always)]
    pub const fn mcan_txbrp(&self) -> &McanTxbrp {
        &self.mcan_txbrp
    }
    #[doc = "0xd0 - MCAN Tx Buffer Add Request"]
    #[inline(always)]
    pub const fn mcan_txbar(&self) -> &McanTxbar {
        &self.mcan_txbar
    }
    #[doc = "0xd4 - MCAN Tx Buffer Cancellation Request"]
    #[inline(always)]
    pub const fn mcan_txbcr(&self) -> &McanTxbcr {
        &self.mcan_txbcr
    }
    #[doc = "0xd8 - MCAN Tx Buffer Transmission Occurred"]
    #[inline(always)]
    pub const fn mcan_txbto(&self) -> &McanTxbto {
        &self.mcan_txbto
    }
    #[doc = "0xdc - MCAN Tx Buffer Cancellation Finished"]
    #[inline(always)]
    pub const fn mcan_txbcf(&self) -> &McanTxbcf {
        &self.mcan_txbcf
    }
    #[doc = "0xe0 - MCAN Tx Buffer Transmission Interrupt Enable"]
    #[inline(always)]
    pub const fn mcan_txbtie(&self) -> &McanTxbtie {
        &self.mcan_txbtie
    }
    #[doc = "0xe4 - MCAN Tx Buffer Cancellation Finished Interrupt Enable"]
    #[inline(always)]
    pub const fn mcan_txbcie(&self) -> &McanTxbcie {
        &self.mcan_txbcie
    }
    #[doc = "0xf0 - MCAN Tx Event FIFO Configuration"]
    #[inline(always)]
    pub const fn mcan_txefc(&self) -> &McanTxefc {
        &self.mcan_txefc
    }
    #[doc = "0xf4 - MCAN Tx Event FIFO Status"]
    #[inline(always)]
    pub const fn mcan_txefs(&self) -> &McanTxefs {
        &self.mcan_txefs
    }
    #[doc = "0xf8 - MCAN Tx Event FIFO Acknowledge"]
    #[inline(always)]
    pub const fn mcan_txefa(&self) -> &McanTxefa {
        &self.mcan_txefa
    }
    #[doc = "0x200 - MCAN Subsystem Revision Register"]
    #[inline(always)]
    pub const fn mcanss_pid(&self) -> &McanssPid {
        &self.mcanss_pid
    }
    #[doc = "0x204 - MCAN Subsystem Control Register"]
    #[inline(always)]
    pub const fn mcanss_ctrl(&self) -> &McanssCtrl {
        &self.mcanss_ctrl
    }
    #[doc = "0x208 - MCAN Subsystem Status Register"]
    #[inline(always)]
    pub const fn mcanss_stat(&self) -> &McanssStat {
        &self.mcanss_stat
    }
    #[doc = "0x20c - MCAN Subsystem Interrupt Clear Shadow Register"]
    #[inline(always)]
    pub const fn mcanss_ics(&self) -> &McanssIcs {
        &self.mcanss_ics
    }
    #[doc = "0x210 - MCAN Subsystem Interrupt Raw Status Register"]
    #[inline(always)]
    pub const fn mcanss_irs(&self) -> &McanssIrs {
        &self.mcanss_irs
    }
    #[doc = "0x214 - MCAN Subsystem Interrupt Enable Clear Shadow Register"]
    #[inline(always)]
    pub const fn mcanss_iecs(&self) -> &McanssIecs {
        &self.mcanss_iecs
    }
    #[doc = "0x218 - MCAN Subsystem Interrupt Enable Register"]
    #[inline(always)]
    pub const fn mcanss_ie(&self) -> &McanssIe {
        &self.mcanss_ie
    }
    #[doc = "0x21c - MCAN Subsystem Masked Interrupt Status. It is the logical AND of IRS and IE for the respecitve bits."]
    #[inline(always)]
    pub const fn mcanss_ies(&self) -> &McanssIes {
        &self.mcanss_ies
    }
    #[doc = "0x220 - MCAN Subsystem End of Interrupt"]
    #[inline(always)]
    pub const fn mcanss_eoi(&self) -> &McanssEoi {
        &self.mcanss_eoi
    }
    #[doc = "0x224 - MCAN Subsystem External Timestamp Prescaler 0"]
    #[inline(always)]
    pub const fn mcanss_ext_ts_prescaler(&self) -> &McanssExtTsPrescaler {
        &self.mcanss_ext_ts_prescaler
    }
    #[doc = "0x228 - MCAN Subsystem External Timestamp Unserviced Interrupts Counter"]
    #[inline(always)]
    pub const fn mcanss_ext_ts_unserviced_intr_cntr(&self) -> &McanssExtTsUnservicedIntrCntr {
        &self.mcanss_ext_ts_unserviced_intr_cntr
    }
    #[doc = "0x400 - MCAN Error Aggregator Revision Register"]
    #[inline(always)]
    pub const fn mcanerr_rev(&self) -> &McanerrRev {
        &self.mcanerr_rev
    }
    #[doc = "0x408 - Each error detection and correction (EDC) controller has a bank of error registers (offsets 0x10 - 0x3B) associated with it. These registers are accessed via an internal serial bus (SVBUS). To access them through the ECC aggregator the controller ID desired must be written to the ECC_VECTOR field, together with the RD_SVBUS trigger and RD_SVBUS_ADDRESS bit field. This initiates the serial read which consummates by setting the RD_SVBUS_DONE bit. At this point the addressed register may be read by a normal CPU read of the appropriate offset address."]
    #[inline(always)]
    pub const fn mcanerr_vector(&self) -> &McanerrVector {
        &self.mcanerr_vector
    }
    #[doc = "0x40c - MCAN Error Misc Status"]
    #[inline(always)]
    pub const fn mcanerr_stat(&self) -> &McanerrStat {
        &self.mcanerr_stat
    }
    #[doc = "0x410 - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_wrap_rev(&self) -> &McanerrWrapRev {
        &self.mcanerr_wrap_rev
    }
    #[doc = "0x414 - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_ctrl(&self) -> &McanerrCtrl {
        &self.mcanerr_ctrl
    }
    #[doc = "0x418 - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_err_ctrl1(&self) -> &McanerrErrCtrl1 {
        &self.mcanerr_err_ctrl1
    }
    #[doc = "0x41c - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_err_ctrl2(&self) -> &McanerrErrCtrl2 {
        &self.mcanerr_err_ctrl2
    }
    #[doc = "0x420 - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_err_stat1(&self) -> &McanerrErrStat1 {
        &self.mcanerr_err_stat1
    }
    #[doc = "0x424 - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_err_stat2(&self) -> &McanerrErrStat2 {
        &self.mcanerr_err_stat2
    }
    #[doc = "0x428 - This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
    #[inline(always)]
    pub const fn mcanerr_err_stat3(&self) -> &McanerrErrStat3 {
        &self.mcanerr_err_stat3
    }
    #[doc = "0x43c - MCAN Single Error Corrected End of Interrupt Register"]
    #[inline(always)]
    pub const fn mcanerr_sec_eoi(&self) -> &McanerrSecEoi {
        &self.mcanerr_sec_eoi
    }
    #[doc = "0x440 - MCAN Single Error Corrected Interrupt Status Register"]
    #[inline(always)]
    pub const fn mcanerr_sec_status(&self) -> &McanerrSecStatus {
        &self.mcanerr_sec_status
    }
    #[doc = "0x480 - MCAN Single Error Corrected Interrupt Enable Set Register"]
    #[inline(always)]
    pub const fn mcanerr_sec_enable_set(&self) -> &McanerrSecEnableSet {
        &self.mcanerr_sec_enable_set
    }
    #[doc = "0x4c0 - MCAN Single Error Corrected Interrupt Enable Clear Register"]
    #[inline(always)]
    pub const fn mcanerr_sec_enable_clr(&self) -> &McanerrSecEnableClr {
        &self.mcanerr_sec_enable_clr
    }
    #[doc = "0x53c - MCAN Double Error Detected End of Interrupt Register"]
    #[inline(always)]
    pub const fn mcanerr_ded_eoi(&self) -> &McanerrDedEoi {
        &self.mcanerr_ded_eoi
    }
    #[doc = "0x540 - MCAN Double Error Detected Interrupt Status Register"]
    #[inline(always)]
    pub const fn mcanerr_ded_status(&self) -> &McanerrDedStatus {
        &self.mcanerr_ded_status
    }
    #[doc = "0x580 - MCAN Double Error Detected Interrupt Enable Set Register"]
    #[inline(always)]
    pub const fn mcanerr_ded_enable_set(&self) -> &McanerrDedEnableSet {
        &self.mcanerr_ded_enable_set
    }
    #[doc = "0x5c0 - MCAN Double Error Detected Interrupt Enable Clear Register"]
    #[inline(always)]
    pub const fn mcanerr_ded_enable_clr(&self) -> &McanerrDedEnableClr {
        &self.mcanerr_ded_enable_clr
    }
    #[doc = "0x600 - MCAN Error Aggregator Enable Set Register"]
    #[inline(always)]
    pub const fn mcanerr_aggr_enable_set(&self) -> &McanerrAggrEnableSet {
        &self.mcanerr_aggr_enable_set
    }
    #[doc = "0x604 - MCAN Error Aggregator Enable Clear Register"]
    #[inline(always)]
    pub const fn mcanerr_aggr_enable_clr(&self) -> &McanerrAggrEnableClr {
        &self.mcanerr_aggr_enable_clr
    }
    #[doc = "0x608 - MCAN Error Aggregator Status Set Register"]
    #[inline(always)]
    pub const fn mcanerr_aggr_status_set(&self) -> &McanerrAggrStatusSet {
        &self.mcanerr_aggr_status_set
    }
    #[doc = "0x60c - MCAN Error Aggregator Status Clear Register"]
    #[inline(always)]
    pub const fn mcanerr_aggr_status_clr(&self) -> &McanerrAggrStatusClr {
        &self.mcanerr_aggr_status_clr
    }
    #[doc = "0x800 - Description Shows module version and module ID"]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x844 - Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS."]
    #[inline(always)]
    pub const fn imask0(&self) -> &Imask0 {
        &self.imask0
    }
    #[doc = "0x848 - Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled."]
    #[inline(always)]
    pub const fn ris0(&self) -> &Ris0 {
        &self.ris0
    }
    #[doc = "0x84c - Masked interrupt status. This is an AND of the IMASK and RIS registers."]
    #[inline(always)]
    pub const fn mis0(&self) -> &Mis0 {
        &self.mis0
    }
    #[doc = "0x850 - Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set."]
    #[inline(always)]
    pub const fn iset0(&self) -> &Iset0 {
        &self.iset0
    }
    #[doc = "0x854 - Interrupt clear. Write a 1 to clear corresponding Interrupt."]
    #[inline(always)]
    pub const fn iclr0(&self) -> &Iclr0 {
        &self.iclr0
    }
    #[doc = "0x864 - Digital Test Bus. This register is used to bring out some internal signals of the peripheral on digital test bus (DTB)."]
    #[inline(always)]
    pub const fn dtb(&self) -> &Dtb {
        &self.dtb
    }
    #[doc = "0x868 - Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS."]
    #[inline(always)]
    pub const fn imask1(&self) -> &Imask1 {
        &self.imask1
    }
    #[doc = "0x86c - Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled."]
    #[inline(always)]
    pub const fn ris1(&self) -> &Ris1 {
        &self.ris1
    }
    #[doc = "0x870 - Masked interrupt status. This is an AND of the IMASK and RIS registers."]
    #[inline(always)]
    pub const fn mis1(&self) -> &Mis1 {
        &self.mis1
    }
    #[doc = "0x874 - Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set."]
    #[inline(always)]
    pub const fn iset1(&self) -> &Iset1 {
        &self.iset1
    }
    #[doc = "0x878 - Interrupt clear. Write a 1 to clear corresponding Interrupt."]
    #[inline(always)]
    pub const fn iclr1(&self) -> &Iclr1 {
        &self.iclr1
    }
    #[doc = "0x904 - Clock Divider. Configuring Clock divider setting for MCAN functional clock."]
    #[inline(always)]
    pub const fn mcanss_clkdiv(&self) -> &McanssClkdiv {
        &self.mcanss_clkdiv
    }
    #[doc = "0x908 - MCANSS clock stop control MMR."]
    #[inline(always)]
    pub const fn mcanss_clkctl(&self) -> &McanssClkctl {
        &self.mcanss_clkctl
    }
    #[doc = "0x90c - MCANSS clock stop status register to indicate status of clock stop mechanism"]
    #[inline(always)]
    pub const fn mcanss_clksts(&self) -> &McanssClksts {
        &self.mcanss_clksts
    }
    #[doc = "0x924 - MCANSS fixed DMA0 control and configuration register"]
    #[inline(always)]
    pub const fn mcanss_dma0_ctl(&self) -> &McanssDma0Ctl {
        &self.mcanss_dma0_ctl
    }
    #[doc = "0x92c - MCANSS fixed DMA1 control and configuration register"]
    #[inline(always)]
    pub const fn mcanss_dma1_ctl(&self) -> &McanssDma1Ctl {
        &self.mcanss_dma1_ctl
    }
    #[doc = "0x938 - Rx buffer (index x) base address. $lt;Internal: Absolute address within MCAN IP: 0x7938$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE001 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits."]
    #[inline(always)]
    pub const fn rxdma_tto_fe0_ba(&self) -> &RxdmaTtoFe0Ba {
        &self.rxdma_tto_fe0_ba
    }
    #[doc = "0x948 - Rx buffer (index x+1) base address $lt;Internal: Absolute address within MCAN IP: 0x7948$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE010 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits."]
    #[inline(always)]
    pub const fn rxdma_tto_fe1_ba(&self) -> &RxdmaTtoFe1Ba {
        &self.rxdma_tto_fe1_ba
    }
    #[doc = "0x950 - Rx Buffer two-to-one DMA mode, hardware NDAT1 value register. The address of this register is programmed as the DMA source address register for moving NDAT1 value during DMA operation. This register is automatically updated on the fly depending on FE001/FE010 (Rxbuf(x)/Rxbuf(x+1)) ongoing transfer."]
    #[inline(always)]
    pub const fn rxdma_tto_ndat1(&self) -> &RxdmaTtoNdat1 {
        &self.rxdma_tto_ndat1
    }
}
#[doc = "MCAN_CREL (r) register accessor: MCAN Core Release Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_crel::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_crel`]
module"]
#[doc(alias = "MCAN_CREL")]
pub type McanCrel = crate::Reg<mcan_crel::McanCrelSpec>;
#[doc = "MCAN Core Release Register"]
pub mod mcan_crel;
#[doc = "MCAN_ENDN (r) register accessor: MCAN Endian Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_endn::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_endn`]
module"]
#[doc(alias = "MCAN_ENDN")]
pub type McanEndn = crate::Reg<mcan_endn::McanEndnSpec>;
#[doc = "MCAN Endian Register"]
pub mod mcan_endn;
#[doc = "MCAN_DBTP (rw) register accessor: This register is only writable if bits CCCR.CCE and CCCR.INIT are set. The CAN bit time may be programed in the range of 4 to 49 time quanta. The CAN time quantum may be programmed in the range of 1 to 32 m_can_cclk periods. tq = (DBRP + 1) mtq. DTSEG1 is the sum of Prop_Seg and Phase_Seg1. DTSEG2 is Phase_Seg2. Therefore the length of the bit time is (programmed values) (DTSEG1 + DTSEG2 + 3) tq or (functional values) (Sync_Seg + Prop_Seg + Phase_Seg1 + Phase_Seg2) tq. The Information Processing Time (IPT) is zero, meaning the data for the next bit is available at the first clock edge after the sample point.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_dbtp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_dbtp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_dbtp`]
module"]
#[doc(alias = "MCAN_DBTP")]
pub type McanDbtp = crate::Reg<mcan_dbtp::McanDbtpSpec>;
#[doc = "This register is only writable if bits CCCR.CCE and CCCR.INIT are set. The CAN bit time may be programed in the range of 4 to 49 time quanta. The CAN time quantum may be programmed in the range of 1 to 32 m_can_cclk periods. tq = (DBRP + 1) mtq. DTSEG1 is the sum of Prop_Seg and Phase_Seg1. DTSEG2 is Phase_Seg2. Therefore the length of the bit time is (programmed values) (DTSEG1 + DTSEG2 + 3) tq or (functional values) (Sync_Seg + Prop_Seg + Phase_Seg1 + Phase_Seg2) tq. The Information Processing Time (IPT) is zero, meaning the data for the next bit is available at the first clock edge after the sample point."]
pub mod mcan_dbtp;
#[doc = "MCAN_TEST (rw) register accessor: Write access to the Test Register has to be enabled by setting bit CCCR.TEST to '1'. All Test Register functions are set to their reset values when bit CCCR.TEST is reset. Loop Back Mode and software control of the internal CAN TX pin are hardware test modes. Programming of TX ? \"00\" may disturb the message transfer on the CAN bus.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_test::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_test::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_test`]
module"]
#[doc(alias = "MCAN_TEST")]
pub type McanTest = crate::Reg<mcan_test::McanTestSpec>;
#[doc = "Write access to the Test Register has to be enabled by setting bit CCCR.TEST to '1'. All Test Register functions are set to their reset values when bit CCCR.TEST is reset. Loop Back Mode and software control of the internal CAN TX pin are hardware test modes. Programming of TX ? \"00\" may disturb the message transfer on the CAN bus."]
pub mod mcan_test;
#[doc = "MCAN_RWD (rw) register accessor: MCAN RAM Watchdog\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rwd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rwd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rwd`]
module"]
#[doc(alias = "MCAN_RWD")]
pub type McanRwd = crate::Reg<mcan_rwd::McanRwdSpec>;
#[doc = "MCAN RAM Watchdog"]
pub mod mcan_rwd;
#[doc = "MCAN_CCCR (rw) register accessor: MCAN CC Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_cccr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_cccr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_cccr`]
module"]
#[doc(alias = "MCAN_CCCR")]
pub type McanCccr = crate::Reg<mcan_cccr::McanCccrSpec>;
#[doc = "MCAN CC Control Register"]
pub mod mcan_cccr;
#[doc = "MCAN_NBTP (rw) register accessor: This register is only writable if bits CCCR.CCE and CCCR.INIT are set. The CAN bit time may be programed in the range of 4 to 385 time quanta. The CAN time quantum may be programmed in the range of 1 to 512 m_can_cclk periods. tq = (NBRP + 1) mtq. NTSEG1 is the sum of Prop_Seg and Phase_Seg1. NTSEG2 is Phase_Seg2. Therefore the length of the bit time is (programmed values) (NTSEG1 + NTSEG2 + 3) tq or (functional values) (Sync_Seg + Prop_Seg + Phase_Seg1 + Phase_Seg2) tq. The Information Processing Time (IPT) is zero, meaning the data for the next bit is available at the first clock edge after the sample point. Note: With a CAN clock of 8 MHz, the reset value of 0x06000A03 configures the MCAN for a bit rate of 500 kBit/s.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_nbtp::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_nbtp::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_nbtp`]
module"]
#[doc(alias = "MCAN_NBTP")]
pub type McanNbtp = crate::Reg<mcan_nbtp::McanNbtpSpec>;
#[doc = "This register is only writable if bits CCCR.CCE and CCCR.INIT are set. The CAN bit time may be programed in the range of 4 to 385 time quanta. The CAN time quantum may be programmed in the range of 1 to 512 m_can_cclk periods. tq = (NBRP + 1) mtq. NTSEG1 is the sum of Prop_Seg and Phase_Seg1. NTSEG2 is Phase_Seg2. Therefore the length of the bit time is (programmed values) (NTSEG1 + NTSEG2 + 3) tq or (functional values) (Sync_Seg + Prop_Seg + Phase_Seg1 + Phase_Seg2) tq. The Information Processing Time (IPT) is zero, meaning the data for the next bit is available at the first clock edge after the sample point. Note: With a CAN clock of 8 MHz, the reset value of 0x06000A03 configures the MCAN for a bit rate of 500 kBit/s."]
pub mod mcan_nbtp;
#[doc = "MCAN_TSCC (rw) register accessor: MCAN Timestamp Counter Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_tscc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_tscc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_tscc`]
module"]
#[doc(alias = "MCAN_TSCC")]
pub type McanTscc = crate::Reg<mcan_tscc::McanTsccSpec>;
#[doc = "MCAN Timestamp Counter Configuration"]
pub mod mcan_tscc;
#[doc = "MCAN_TSCV (rw) register accessor: MCAN Timestamp Counter Value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_tscv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_tscv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_tscv`]
module"]
#[doc(alias = "MCAN_TSCV")]
pub type McanTscv = crate::Reg<mcan_tscv::McanTscvSpec>;
#[doc = "MCAN Timestamp Counter Value"]
pub mod mcan_tscv;
#[doc = "MCAN_TOCC (rw) register accessor: MCAN Timeout Counter Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_tocc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_tocc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_tocc`]
module"]
#[doc(alias = "MCAN_TOCC")]
pub type McanTocc = crate::Reg<mcan_tocc::McanToccSpec>;
#[doc = "MCAN Timeout Counter Configuration"]
pub mod mcan_tocc;
#[doc = "MCAN_TOCV (rw) register accessor: MCAN Timeout Counter Value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_tocv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_tocv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_tocv`]
module"]
#[doc(alias = "MCAN_TOCV")]
pub type McanTocv = crate::Reg<mcan_tocv::McanTocvSpec>;
#[doc = "MCAN Timeout Counter Value"]
pub mod mcan_tocv;
#[doc = "MCAN_ECR (r) register accessor: MCAN Error Counter Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ecr::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ecr`]
module"]
#[doc(alias = "MCAN_ECR")]
pub type McanEcr = crate::Reg<mcan_ecr::McanEcrSpec>;
#[doc = "MCAN Error Counter Register"]
pub mod mcan_ecr;
#[doc = "MCAN_PSR (r) register accessor: MCAN Protocol Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_psr::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_psr`]
module"]
#[doc(alias = "MCAN_PSR")]
pub type McanPsr = crate::Reg<mcan_psr::McanPsrSpec>;
#[doc = "MCAN Protocol Status Register"]
pub mod mcan_psr;
#[doc = "MCAN_TDCR (rw) register accessor: MCAN Transmitter Delay Compensation Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_tdcr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_tdcr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_tdcr`]
module"]
#[doc(alias = "MCAN_TDCR")]
pub type McanTdcr = crate::Reg<mcan_tdcr::McanTdcrSpec>;
#[doc = "MCAN Transmitter Delay Compensation Register"]
pub mod mcan_tdcr;
#[doc = "MCAN_IR (rw) register accessor: The flags are set when one of the listed conditions is detected (edge-sensitive). The flags remain set until the Host clears them. Aflag is cleared by writing a '1' to the corresponding bit position. Writing a '0' has no effect. Ahard reset will clear the register. The configuration of IE controls whether an interrupt is generated. The configuration of ILS controls on which interrupt line an interrupt is signalled.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ir::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ir::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ir`]
module"]
#[doc(alias = "MCAN_IR")]
pub type McanIr = crate::Reg<mcan_ir::McanIrSpec>;
#[doc = "The flags are set when one of the listed conditions is detected (edge-sensitive). The flags remain set until the Host clears them. Aflag is cleared by writing a '1' to the corresponding bit position. Writing a '0' has no effect. Ahard reset will clear the register. The configuration of IE controls whether an interrupt is generated. The configuration of ILS controls on which interrupt line an interrupt is signalled."]
pub mod mcan_ir;
#[doc = "MCAN_IE (rw) register accessor: MCAN Interrupt Enable\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ie::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ie::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ie`]
module"]
#[doc(alias = "MCAN_IE")]
pub type McanIe = crate::Reg<mcan_ie::McanIeSpec>;
#[doc = "MCAN Interrupt Enable"]
pub mod mcan_ie;
#[doc = "MCAN_ILS (rw) register accessor: The Interrupt Line Select register assigns an interrupt generated by a specific interrupt flag from the Interrupt Register to one of the two module interrupt lines. For interrupt generation the respective interrupt line has to be enabled via ILE.EINT0 and ILE.EINT1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ils::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ils::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ils`]
module"]
#[doc(alias = "MCAN_ILS")]
pub type McanIls = crate::Reg<mcan_ils::McanIlsSpec>;
#[doc = "The Interrupt Line Select register assigns an interrupt generated by a specific interrupt flag from the Interrupt Register to one of the two module interrupt lines. For interrupt generation the respective interrupt line has to be enabled via ILE.EINT0 and ILE.EINT1."]
pub mod mcan_ils;
#[doc = "MCAN_ILE (rw) register accessor: MCAN Interrupt Line Enable\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ile::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ile::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ile`]
module"]
#[doc(alias = "MCAN_ILE")]
pub type McanIle = crate::Reg<mcan_ile::McanIleSpec>;
#[doc = "MCAN Interrupt Line Enable"]
pub mod mcan_ile;
#[doc = "MCAN_GFC (rw) register accessor: MCAN Global Filter Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_gfc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_gfc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_gfc`]
module"]
#[doc(alias = "MCAN_GFC")]
pub type McanGfc = crate::Reg<mcan_gfc::McanGfcSpec>;
#[doc = "MCAN Global Filter Configuration"]
pub mod mcan_gfc;
#[doc = "MCAN_SIDFC (rw) register accessor: MCAN Standard ID Filter Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_sidfc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_sidfc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_sidfc`]
module"]
#[doc(alias = "MCAN_SIDFC")]
pub type McanSidfc = crate::Reg<mcan_sidfc::McanSidfcSpec>;
#[doc = "MCAN Standard ID Filter Configuration"]
pub mod mcan_sidfc;
#[doc = "MCAN_XIDFC (rw) register accessor: MCAN Extended ID Filter Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_xidfc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_xidfc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_xidfc`]
module"]
#[doc(alias = "MCAN_XIDFC")]
pub type McanXidfc = crate::Reg<mcan_xidfc::McanXidfcSpec>;
#[doc = "MCAN Extended ID Filter Configuration"]
pub mod mcan_xidfc;
#[doc = "MCAN_XIDAM (rw) register accessor: MCAN Extended ID and Mask\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_xidam::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_xidam::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_xidam`]
module"]
#[doc(alias = "MCAN_XIDAM")]
pub type McanXidam = crate::Reg<mcan_xidam::McanXidamSpec>;
#[doc = "MCAN Extended ID and Mask"]
pub mod mcan_xidam;
#[doc = "MCAN_HPMS (r) register accessor: This register is updated every time a Message ID filter element configured to generate a priority event matches. This can be used to monitor the status of incoming high priority messages and to enable fast access to these messages.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_hpms::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_hpms`]
module"]
#[doc(alias = "MCAN_HPMS")]
pub type McanHpms = crate::Reg<mcan_hpms::McanHpmsSpec>;
#[doc = "This register is updated every time a Message ID filter element configured to generate a priority event matches. This can be used to monitor the status of incoming high priority messages and to enable fast access to these messages."]
pub mod mcan_hpms;
#[doc = "MCAN_NDAT1 (rw) register accessor: MCAN New Data 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ndat1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ndat1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ndat1`]
module"]
#[doc(alias = "MCAN_NDAT1")]
pub type McanNdat1 = crate::Reg<mcan_ndat1::McanNdat1Spec>;
#[doc = "MCAN New Data 1"]
pub mod mcan_ndat1;
#[doc = "MCAN_NDAT2 (rw) register accessor: MCAN New Data 2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ndat2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ndat2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_ndat2`]
module"]
#[doc(alias = "MCAN_NDAT2")]
pub type McanNdat2 = crate::Reg<mcan_ndat2::McanNdat2Spec>;
#[doc = "MCAN New Data 2"]
pub mod mcan_ndat2;
#[doc = "MCAN_RXF0C (rw) register accessor: MCAN Rx FIFO 0 Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxf0c::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxf0c::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxf0c`]
module"]
#[doc(alias = "MCAN_RXF0C")]
pub type McanRxf0c = crate::Reg<mcan_rxf0c::McanRxf0cSpec>;
#[doc = "MCAN Rx FIFO 0 Configuration"]
pub mod mcan_rxf0c;
#[doc = "MCAN_RXF0S (r) register accessor: MCAN Rx FIFO 0 Status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxf0s::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxf0s`]
module"]
#[doc(alias = "MCAN_RXF0S")]
pub type McanRxf0s = crate::Reg<mcan_rxf0s::McanRxf0sSpec>;
#[doc = "MCAN Rx FIFO 0 Status"]
pub mod mcan_rxf0s;
#[doc = "MCAN_RXF0A (rw) register accessor: MCAN Rx FIFO 0 Acknowledge\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxf0a::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxf0a::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxf0a`]
module"]
#[doc(alias = "MCAN_RXF0A")]
pub type McanRxf0a = crate::Reg<mcan_rxf0a::McanRxf0aSpec>;
#[doc = "MCAN Rx FIFO 0 Acknowledge"]
pub mod mcan_rxf0a;
#[doc = "MCAN_RXBC (rw) register accessor: MCAN Rx Buffer Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxbc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxbc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxbc`]
module"]
#[doc(alias = "MCAN_RXBC")]
pub type McanRxbc = crate::Reg<mcan_rxbc::McanRxbcSpec>;
#[doc = "MCAN Rx Buffer Configuration"]
pub mod mcan_rxbc;
#[doc = "MCAN_RXF1C (rw) register accessor: MCAN Rx FIFO 1 Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxf1c::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxf1c::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxf1c`]
module"]
#[doc(alias = "MCAN_RXF1C")]
pub type McanRxf1c = crate::Reg<mcan_rxf1c::McanRxf1cSpec>;
#[doc = "MCAN Rx FIFO 1 Configuration"]
pub mod mcan_rxf1c;
#[doc = "MCAN_RXF1S (r) register accessor: MCAN Rx FIFO 1 Status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxf1s::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxf1s`]
module"]
#[doc(alias = "MCAN_RXF1S")]
pub type McanRxf1s = crate::Reg<mcan_rxf1s::McanRxf1sSpec>;
#[doc = "MCAN Rx FIFO 1 Status"]
pub mod mcan_rxf1s;
#[doc = "MCAN_RXF1A (rw) register accessor: MCAN Rx FIFO 1 Acknowledge\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxf1a::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxf1a::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxf1a`]
module"]
#[doc(alias = "MCAN_RXF1A")]
pub type McanRxf1a = crate::Reg<mcan_rxf1a::McanRxf1aSpec>;
#[doc = "MCAN Rx FIFO 1 Acknowledge"]
pub mod mcan_rxf1a;
#[doc = "MCAN_RXESC (rw) register accessor: Configures the number of data bytes belonging to an Rx Buffer / Rx FIFO element. Data field sizes $gt;8 bytes are intended for CAN FD operation only.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxesc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxesc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_rxesc`]
module"]
#[doc(alias = "MCAN_RXESC")]
pub type McanRxesc = crate::Reg<mcan_rxesc::McanRxescSpec>;
#[doc = "Configures the number of data bytes belonging to an Rx Buffer / Rx FIFO element. Data field sizes $gt;8 bytes are intended for CAN FD operation only."]
pub mod mcan_rxesc;
#[doc = "MCAN_TXBC (rw) register accessor: MCAN Tx Buffer Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txbc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbc`]
module"]
#[doc(alias = "MCAN_TXBC")]
pub type McanTxbc = crate::Reg<mcan_txbc::McanTxbcSpec>;
#[doc = "MCAN Tx Buffer Configuration"]
pub mod mcan_txbc;
#[doc = "MCAN_TXFQS (r) register accessor: The Tx FIFO/Queue status is related to the pending Tx requests listed in register TXBRP. Therefore the effect of Add/Cancellation requests may be delayed due to a running Tx scan (TXBRP not yet updated).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txfqs::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txfqs`]
module"]
#[doc(alias = "MCAN_TXFQS")]
pub type McanTxfqs = crate::Reg<mcan_txfqs::McanTxfqsSpec>;
#[doc = "The Tx FIFO/Queue status is related to the pending Tx requests listed in register TXBRP. Therefore the effect of Add/Cancellation requests may be delayed due to a running Tx scan (TXBRP not yet updated)."]
pub mod mcan_txfqs;
#[doc = "MCAN_TXESC (rw) register accessor: Configures the number of data bytes belonging to a Tx Buffer element. Data field sizes $gt; 8 bytes are intended for CAN FD operation only.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txesc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txesc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txesc`]
module"]
#[doc(alias = "MCAN_TXESC")]
pub type McanTxesc = crate::Reg<mcan_txesc::McanTxescSpec>;
#[doc = "Configures the number of data bytes belonging to a Tx Buffer element. Data field sizes $gt; 8 bytes are intended for CAN FD operation only."]
pub mod mcan_txesc;
#[doc = "MCAN_TXBRP (r) register accessor: MCAN Tx Buffer Request Pending\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbrp::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbrp`]
module"]
#[doc(alias = "MCAN_TXBRP")]
pub type McanTxbrp = crate::Reg<mcan_txbrp::McanTxbrpSpec>;
#[doc = "MCAN Tx Buffer Request Pending"]
pub mod mcan_txbrp;
#[doc = "MCAN_TXBAR (rw) register accessor: MCAN Tx Buffer Add Request\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbar::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txbar::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbar`]
module"]
#[doc(alias = "MCAN_TXBAR")]
pub type McanTxbar = crate::Reg<mcan_txbar::McanTxbarSpec>;
#[doc = "MCAN Tx Buffer Add Request"]
pub mod mcan_txbar;
#[doc = "MCAN_TXBCR (rw) register accessor: MCAN Tx Buffer Cancellation Request\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbcr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txbcr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbcr`]
module"]
#[doc(alias = "MCAN_TXBCR")]
pub type McanTxbcr = crate::Reg<mcan_txbcr::McanTxbcrSpec>;
#[doc = "MCAN Tx Buffer Cancellation Request"]
pub mod mcan_txbcr;
#[doc = "MCAN_TXBTO (r) register accessor: MCAN Tx Buffer Transmission Occurred\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbto::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbto`]
module"]
#[doc(alias = "MCAN_TXBTO")]
pub type McanTxbto = crate::Reg<mcan_txbto::McanTxbtoSpec>;
#[doc = "MCAN Tx Buffer Transmission Occurred"]
pub mod mcan_txbto;
#[doc = "MCAN_TXBCF (r) register accessor: MCAN Tx Buffer Cancellation Finished\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbcf::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbcf`]
module"]
#[doc(alias = "MCAN_TXBCF")]
pub type McanTxbcf = crate::Reg<mcan_txbcf::McanTxbcfSpec>;
#[doc = "MCAN Tx Buffer Cancellation Finished"]
pub mod mcan_txbcf;
#[doc = "MCAN_TXBTIE (rw) register accessor: MCAN Tx Buffer Transmission Interrupt Enable\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbtie::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txbtie::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbtie`]
module"]
#[doc(alias = "MCAN_TXBTIE")]
pub type McanTxbtie = crate::Reg<mcan_txbtie::McanTxbtieSpec>;
#[doc = "MCAN Tx Buffer Transmission Interrupt Enable"]
pub mod mcan_txbtie;
#[doc = "MCAN_TXBCIE (rw) register accessor: MCAN Tx Buffer Cancellation Finished Interrupt Enable\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbcie::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txbcie::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txbcie`]
module"]
#[doc(alias = "MCAN_TXBCIE")]
pub type McanTxbcie = crate::Reg<mcan_txbcie::McanTxbcieSpec>;
#[doc = "MCAN Tx Buffer Cancellation Finished Interrupt Enable"]
pub mod mcan_txbcie;
#[doc = "MCAN_TXEFC (rw) register accessor: MCAN Tx Event FIFO Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txefc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txefc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txefc`]
module"]
#[doc(alias = "MCAN_TXEFC")]
pub type McanTxefc = crate::Reg<mcan_txefc::McanTxefcSpec>;
#[doc = "MCAN Tx Event FIFO Configuration"]
pub mod mcan_txefc;
#[doc = "MCAN_TXEFS (r) register accessor: MCAN Tx Event FIFO Status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txefs::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txefs`]
module"]
#[doc(alias = "MCAN_TXEFS")]
pub type McanTxefs = crate::Reg<mcan_txefs::McanTxefsSpec>;
#[doc = "MCAN Tx Event FIFO Status"]
pub mod mcan_txefs;
#[doc = "MCAN_TXEFA (rw) register accessor: MCAN Tx Event FIFO Acknowledge\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txefa::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txefa::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcan_txefa`]
module"]
#[doc(alias = "MCAN_TXEFA")]
pub type McanTxefa = crate::Reg<mcan_txefa::McanTxefaSpec>;
#[doc = "MCAN Tx Event FIFO Acknowledge"]
pub mod mcan_txefa;
#[doc = "MCANSS_PID (r) register accessor: MCAN Subsystem Revision Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_pid::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_pid`]
module"]
#[doc(alias = "MCANSS_PID")]
pub type McanssPid = crate::Reg<mcanss_pid::McanssPidSpec>;
#[doc = "MCAN Subsystem Revision Register"]
pub mod mcanss_pid;
#[doc = "MCANSS_CTRL (rw) register accessor: MCAN Subsystem Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_ctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_ctrl`]
module"]
#[doc(alias = "MCANSS_CTRL")]
pub type McanssCtrl = crate::Reg<mcanss_ctrl::McanssCtrlSpec>;
#[doc = "MCAN Subsystem Control Register"]
pub mod mcanss_ctrl;
#[doc = "MCANSS_STAT (r) register accessor: MCAN Subsystem Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_stat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_stat`]
module"]
#[doc(alias = "MCANSS_STAT")]
pub type McanssStat = crate::Reg<mcanss_stat::McanssStatSpec>;
#[doc = "MCAN Subsystem Status Register"]
pub mod mcanss_stat;
#[doc = "MCANSS_ICS (w) register accessor: MCAN Subsystem Interrupt Clear Shadow Register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_ics::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_ics`]
module"]
#[doc(alias = "MCANSS_ICS")]
pub type McanssIcs = crate::Reg<mcanss_ics::McanssIcsSpec>;
#[doc = "MCAN Subsystem Interrupt Clear Shadow Register"]
pub mod mcanss_ics;
#[doc = "MCANSS_IRS (rw) register accessor: MCAN Subsystem Interrupt Raw Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_irs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_irs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_irs`]
module"]
#[doc(alias = "MCANSS_IRS")]
pub type McanssIrs = crate::Reg<mcanss_irs::McanssIrsSpec>;
#[doc = "MCAN Subsystem Interrupt Raw Status Register"]
pub mod mcanss_irs;
#[doc = "MCANSS_IECS (rw) register accessor: MCAN Subsystem Interrupt Enable Clear Shadow Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_iecs::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_iecs::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_iecs`]
module"]
#[doc(alias = "MCANSS_IECS")]
pub type McanssIecs = crate::Reg<mcanss_iecs::McanssIecsSpec>;
#[doc = "MCAN Subsystem Interrupt Enable Clear Shadow Register"]
pub mod mcanss_iecs;
#[doc = "MCANSS_IE (rw) register accessor: MCAN Subsystem Interrupt Enable Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ie::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_ie::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_ie`]
module"]
#[doc(alias = "MCANSS_IE")]
pub type McanssIe = crate::Reg<mcanss_ie::McanssIeSpec>;
#[doc = "MCAN Subsystem Interrupt Enable Register"]
pub mod mcanss_ie;
#[doc = "MCANSS_IES (r) register accessor: MCAN Subsystem Masked Interrupt Status. It is the logical AND of IRS and IE for the respecitve bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ies::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_ies`]
module"]
#[doc(alias = "MCANSS_IES")]
pub type McanssIes = crate::Reg<mcanss_ies::McanssIesSpec>;
#[doc = "MCAN Subsystem Masked Interrupt Status. It is the logical AND of IRS and IE for the respecitve bits."]
pub mod mcanss_ies;
#[doc = "MCANSS_EOI (rw) register accessor: MCAN Subsystem End of Interrupt\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_eoi::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_eoi::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_eoi`]
module"]
#[doc(alias = "MCANSS_EOI")]
pub type McanssEoi = crate::Reg<mcanss_eoi::McanssEoiSpec>;
#[doc = "MCAN Subsystem End of Interrupt"]
pub mod mcanss_eoi;
#[doc = "MCANSS_EXT_TS_PRESCALER (rw) register accessor: MCAN Subsystem External Timestamp Prescaler 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ext_ts_prescaler::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_ext_ts_prescaler::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_ext_ts_prescaler`]
module"]
#[doc(alias = "MCANSS_EXT_TS_PRESCALER")]
pub type McanssExtTsPrescaler = crate::Reg<mcanss_ext_ts_prescaler::McanssExtTsPrescalerSpec>;
#[doc = "MCAN Subsystem External Timestamp Prescaler 0"]
pub mod mcanss_ext_ts_prescaler;
#[doc = "MCANSS_EXT_TS_UNSERVICED_INTR_CNTR (r) register accessor: MCAN Subsystem External Timestamp Unserviced Interrupts Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ext_ts_unserviced_intr_cntr::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_ext_ts_unserviced_intr_cntr`]
module"]
#[doc(alias = "MCANSS_EXT_TS_UNSERVICED_INTR_CNTR")]
pub type McanssExtTsUnservicedIntrCntr =
    crate::Reg<mcanss_ext_ts_unserviced_intr_cntr::McanssExtTsUnservicedIntrCntrSpec>;
#[doc = "MCAN Subsystem External Timestamp Unserviced Interrupts Counter"]
pub mod mcanss_ext_ts_unserviced_intr_cntr;
#[doc = "MCANERR_REV (r) register accessor: MCAN Error Aggregator Revision Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_rev::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_rev`]
module"]
#[doc(alias = "MCANERR_REV")]
pub type McanerrRev = crate::Reg<mcanerr_rev::McanerrRevSpec>;
#[doc = "MCAN Error Aggregator Revision Register"]
pub mod mcanerr_rev;
#[doc = "MCANERR_VECTOR (rw) register accessor: Each error detection and correction (EDC) controller has a bank of error registers (offsets 0x10 - 0x3B) associated with it. These registers are accessed via an internal serial bus (SVBUS). To access them through the ECC aggregator the controller ID desired must be written to the ECC_VECTOR field, together with the RD_SVBUS trigger and RD_SVBUS_ADDRESS bit field. This initiates the serial read which consummates by setting the RD_SVBUS_DONE bit. At this point the addressed register may be read by a normal CPU read of the appropriate offset address.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_vector::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_vector::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_vector`]
module"]
#[doc(alias = "MCANERR_VECTOR")]
pub type McanerrVector = crate::Reg<mcanerr_vector::McanerrVectorSpec>;
#[doc = "Each error detection and correction (EDC) controller has a bank of error registers (offsets 0x10 - 0x3B) associated with it. These registers are accessed via an internal serial bus (SVBUS). To access them through the ECC aggregator the controller ID desired must be written to the ECC_VECTOR field, together with the RD_SVBUS trigger and RD_SVBUS_ADDRESS bit field. This initiates the serial read which consummates by setting the RD_SVBUS_DONE bit. At this point the addressed register may be read by a normal CPU read of the appropriate offset address."]
pub mod mcanerr_vector;
#[doc = "MCANERR_STAT (r) register accessor: MCAN Error Misc Status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_stat::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_stat`]
module"]
#[doc(alias = "MCANERR_STAT")]
pub type McanerrStat = crate::Reg<mcanerr_stat::McanerrStatSpec>;
#[doc = "MCAN Error Misc Status"]
pub mod mcanerr_stat;
#[doc = "MCANERR_WRAP_REV (r) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_wrap_rev::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_wrap_rev`]
module"]
#[doc(alias = "MCANERR_WRAP_REV")]
pub type McanerrWrapRev = crate::Reg<mcanerr_wrap_rev::McanerrWrapRevSpec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_wrap_rev;
#[doc = "MCANERR_CTRL (rw) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ctrl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ctrl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_ctrl`]
module"]
#[doc(alias = "MCANERR_CTRL")]
pub type McanerrCtrl = crate::Reg<mcanerr_ctrl::McanerrCtrlSpec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_ctrl;
#[doc = "MCANERR_ERR_CTRL1 (rw) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_ctrl1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_err_ctrl1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_err_ctrl1`]
module"]
#[doc(alias = "MCANERR_ERR_CTRL1")]
pub type McanerrErrCtrl1 = crate::Reg<mcanerr_err_ctrl1::McanerrErrCtrl1Spec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_err_ctrl1;
#[doc = "MCANERR_ERR_CTRL2 (rw) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_ctrl2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_err_ctrl2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_err_ctrl2`]
module"]
#[doc(alias = "MCANERR_ERR_CTRL2")]
pub type McanerrErrCtrl2 = crate::Reg<mcanerr_err_ctrl2::McanerrErrCtrl2Spec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_err_ctrl2;
#[doc = "MCANERR_ERR_STAT1 (rw) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_stat1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_err_stat1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_err_stat1`]
module"]
#[doc(alias = "MCANERR_ERR_STAT1")]
pub type McanerrErrStat1 = crate::Reg<mcanerr_err_stat1::McanerrErrStat1Spec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_err_stat1;
#[doc = "MCANERR_ERR_STAT2 (r) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_stat2::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_err_stat2`]
module"]
#[doc(alias = "MCANERR_ERR_STAT2")]
pub type McanerrErrStat2 = crate::Reg<mcanerr_err_stat2::McanerrErrStat2Spec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_err_stat2;
#[doc = "MCANERR_ERR_STAT3 (rw) register accessor: This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_stat3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_err_stat3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_err_stat3`]
module"]
#[doc(alias = "MCANERR_ERR_STAT3")]
pub type McanerrErrStat3 = crate::Reg<mcanerr_err_stat3::McanerrErrStat3Spec>;
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register."]
pub mod mcanerr_err_stat3;
#[doc = "MCANERR_SEC_EOI (rw) register accessor: MCAN Single Error Corrected End of Interrupt Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_sec_eoi::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_sec_eoi::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_sec_eoi`]
module"]
#[doc(alias = "MCANERR_SEC_EOI")]
pub type McanerrSecEoi = crate::Reg<mcanerr_sec_eoi::McanerrSecEoiSpec>;
#[doc = "MCAN Single Error Corrected End of Interrupt Register"]
pub mod mcanerr_sec_eoi;
#[doc = "MCANERR_SEC_STATUS (rw) register accessor: MCAN Single Error Corrected Interrupt Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_sec_status::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_sec_status::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_sec_status`]
module"]
#[doc(alias = "MCANERR_SEC_STATUS")]
pub type McanerrSecStatus = crate::Reg<mcanerr_sec_status::McanerrSecStatusSpec>;
#[doc = "MCAN Single Error Corrected Interrupt Status Register"]
pub mod mcanerr_sec_status;
#[doc = "MCANERR_SEC_ENABLE_SET (rw) register accessor: MCAN Single Error Corrected Interrupt Enable Set Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_sec_enable_set::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_sec_enable_set::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_sec_enable_set`]
module"]
#[doc(alias = "MCANERR_SEC_ENABLE_SET")]
pub type McanerrSecEnableSet = crate::Reg<mcanerr_sec_enable_set::McanerrSecEnableSetSpec>;
#[doc = "MCAN Single Error Corrected Interrupt Enable Set Register"]
pub mod mcanerr_sec_enable_set;
#[doc = "MCANERR_SEC_ENABLE_CLR (rw) register accessor: MCAN Single Error Corrected Interrupt Enable Clear Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_sec_enable_clr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_sec_enable_clr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_sec_enable_clr`]
module"]
#[doc(alias = "MCANERR_SEC_ENABLE_CLR")]
pub type McanerrSecEnableClr = crate::Reg<mcanerr_sec_enable_clr::McanerrSecEnableClrSpec>;
#[doc = "MCAN Single Error Corrected Interrupt Enable Clear Register"]
pub mod mcanerr_sec_enable_clr;
#[doc = "MCANERR_DED_EOI (rw) register accessor: MCAN Double Error Detected End of Interrupt Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ded_eoi::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ded_eoi::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_ded_eoi`]
module"]
#[doc(alias = "MCANERR_DED_EOI")]
pub type McanerrDedEoi = crate::Reg<mcanerr_ded_eoi::McanerrDedEoiSpec>;
#[doc = "MCAN Double Error Detected End of Interrupt Register"]
pub mod mcanerr_ded_eoi;
#[doc = "MCANERR_DED_STATUS (rw) register accessor: MCAN Double Error Detected Interrupt Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ded_status::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ded_status::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_ded_status`]
module"]
#[doc(alias = "MCANERR_DED_STATUS")]
pub type McanerrDedStatus = crate::Reg<mcanerr_ded_status::McanerrDedStatusSpec>;
#[doc = "MCAN Double Error Detected Interrupt Status Register"]
pub mod mcanerr_ded_status;
#[doc = "MCANERR_DED_ENABLE_SET (rw) register accessor: MCAN Double Error Detected Interrupt Enable Set Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ded_enable_set::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ded_enable_set::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_ded_enable_set`]
module"]
#[doc(alias = "MCANERR_DED_ENABLE_SET")]
pub type McanerrDedEnableSet = crate::Reg<mcanerr_ded_enable_set::McanerrDedEnableSetSpec>;
#[doc = "MCAN Double Error Detected Interrupt Enable Set Register"]
pub mod mcanerr_ded_enable_set;
#[doc = "MCANERR_DED_ENABLE_CLR (rw) register accessor: MCAN Double Error Detected Interrupt Enable Clear Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ded_enable_clr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ded_enable_clr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_ded_enable_clr`]
module"]
#[doc(alias = "MCANERR_DED_ENABLE_CLR")]
pub type McanerrDedEnableClr = crate::Reg<mcanerr_ded_enable_clr::McanerrDedEnableClrSpec>;
#[doc = "MCAN Double Error Detected Interrupt Enable Clear Register"]
pub mod mcanerr_ded_enable_clr;
#[doc = "MCANERR_AGGR_ENABLE_SET (rw) register accessor: MCAN Error Aggregator Enable Set Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_aggr_enable_set::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_aggr_enable_set::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_aggr_enable_set`]
module"]
#[doc(alias = "MCANERR_AGGR_ENABLE_SET")]
pub type McanerrAggrEnableSet = crate::Reg<mcanerr_aggr_enable_set::McanerrAggrEnableSetSpec>;
#[doc = "MCAN Error Aggregator Enable Set Register"]
pub mod mcanerr_aggr_enable_set;
#[doc = "MCANERR_AGGR_ENABLE_CLR (rw) register accessor: MCAN Error Aggregator Enable Clear Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_aggr_enable_clr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_aggr_enable_clr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_aggr_enable_clr`]
module"]
#[doc(alias = "MCANERR_AGGR_ENABLE_CLR")]
pub type McanerrAggrEnableClr = crate::Reg<mcanerr_aggr_enable_clr::McanerrAggrEnableClrSpec>;
#[doc = "MCAN Error Aggregator Enable Clear Register"]
pub mod mcanerr_aggr_enable_clr;
#[doc = "MCANERR_AGGR_STATUS_SET (rw) register accessor: MCAN Error Aggregator Status Set Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_aggr_status_set::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_aggr_status_set::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_aggr_status_set`]
module"]
#[doc(alias = "MCANERR_AGGR_STATUS_SET")]
pub type McanerrAggrStatusSet = crate::Reg<mcanerr_aggr_status_set::McanerrAggrStatusSetSpec>;
#[doc = "MCAN Error Aggregator Status Set Register"]
pub mod mcanerr_aggr_status_set;
#[doc = "MCANERR_AGGR_STATUS_CLR (rw) register accessor: MCAN Error Aggregator Status Clear Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_aggr_status_clr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_aggr_status_clr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanerr_aggr_status_clr`]
module"]
#[doc(alias = "MCANERR_AGGR_STATUS_CLR")]
pub type McanerrAggrStatusClr = crate::Reg<mcanerr_aggr_status_clr::McanerrAggrStatusClrSpec>;
#[doc = "MCAN Error Aggregator Status Clear Register"]
pub mod mcanerr_aggr_status_clr;
#[doc = "DESC (r) register accessor: Description Shows module version and module ID\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "Description Shows module version and module ID"]
pub mod desc;
#[doc = "IMASK0 (rw) register accessor: Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imask0`]
module"]
#[doc(alias = "IMASK0")]
pub type Imask0 = crate::Reg<imask0::Imask0Spec>;
#[doc = "Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS."]
pub mod imask0;
#[doc = "RIS0 (r) register accessor: Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ris0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ris0`]
module"]
#[doc(alias = "RIS0")]
pub type Ris0 = crate::Reg<ris0::Ris0Spec>;
#[doc = "Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled."]
pub mod ris0;
#[doc = "MIS0 (r) register accessor: Masked interrupt status. This is an AND of the IMASK and RIS registers.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mis0::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mis0`]
module"]
#[doc(alias = "MIS0")]
pub type Mis0 = crate::Reg<mis0::Mis0Spec>;
#[doc = "Masked interrupt status. This is an AND of the IMASK and RIS registers."]
pub mod mis0;
#[doc = "ISET0 (w) register accessor: Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iset0`]
module"]
#[doc(alias = "ISET0")]
pub type Iset0 = crate::Reg<iset0::Iset0Spec>;
#[doc = "Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set."]
pub mod iset0;
#[doc = "ICLR0 (w) register accessor: Interrupt clear. Write a 1 to clear corresponding Interrupt.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iclr0`]
module"]
#[doc(alias = "ICLR0")]
pub type Iclr0 = crate::Reg<iclr0::Iclr0Spec>;
#[doc = "Interrupt clear. Write a 1 to clear corresponding Interrupt."]
pub mod iclr0;
#[doc = "DTB (rw) register accessor: Digital Test Bus. This register is used to bring out some internal signals of the peripheral on digital test bus (DTB).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtb::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtb::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtb`]
module"]
#[doc(alias = "DTB")]
pub type Dtb = crate::Reg<dtb::DtbSpec>;
#[doc = "Digital Test Bus. This register is used to bring out some internal signals of the peripheral on digital test bus (DTB)."]
pub mod dtb;
#[doc = "IMASK1 (rw) register accessor: Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@imask1`]
module"]
#[doc(alias = "IMASK1")]
pub type Imask1 = crate::Reg<imask1::Imask1Spec>;
#[doc = "Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS."]
pub mod imask1;
#[doc = "RIS1 (r) register accessor: Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ris1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ris1`]
module"]
#[doc(alias = "RIS1")]
pub type Ris1 = crate::Reg<ris1::Ris1Spec>;
#[doc = "Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled."]
pub mod ris1;
#[doc = "MIS1 (r) register accessor: Masked interrupt status. This is an AND of the IMASK and RIS registers.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mis1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mis1`]
module"]
#[doc(alias = "MIS1")]
pub type Mis1 = crate::Reg<mis1::Mis1Spec>;
#[doc = "Masked interrupt status. This is an AND of the IMASK and RIS registers."]
pub mod mis1;
#[doc = "ISET1 (w) register accessor: Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iset1`]
module"]
#[doc(alias = "ISET1")]
pub type Iset1 = crate::Reg<iset1::Iset1Spec>;
#[doc = "Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set."]
pub mod iset1;
#[doc = "ICLR1 (w) register accessor: Interrupt clear. Write a 1 to clear corresponding Interrupt.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr1::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iclr1`]
module"]
#[doc(alias = "ICLR1")]
pub type Iclr1 = crate::Reg<iclr1::Iclr1Spec>;
#[doc = "Interrupt clear. Write a 1 to clear corresponding Interrupt."]
pub mod iclr1;
#[doc = "MCANSS_CLKDIV (rw) register accessor: Clock Divider. Configuring Clock divider setting for MCAN functional clock.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_clkdiv::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_clkdiv::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_clkdiv`]
module"]
#[doc(alias = "MCANSS_CLKDIV")]
pub type McanssClkdiv = crate::Reg<mcanss_clkdiv::McanssClkdivSpec>;
#[doc = "Clock Divider. Configuring Clock divider setting for MCAN functional clock."]
pub mod mcanss_clkdiv;
#[doc = "MCANSS_CLKCTL (rw) register accessor: MCANSS clock stop control MMR.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_clkctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_clkctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_clkctl`]
module"]
#[doc(alias = "MCANSS_CLKCTL")]
pub type McanssClkctl = crate::Reg<mcanss_clkctl::McanssClkctlSpec>;
#[doc = "MCANSS clock stop control MMR."]
pub mod mcanss_clkctl;
#[doc = "MCANSS_CLKSTS (r) register accessor: MCANSS clock stop status register to indicate status of clock stop mechanism\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_clksts::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_clksts`]
module"]
#[doc(alias = "MCANSS_CLKSTS")]
pub type McanssClksts = crate::Reg<mcanss_clksts::McanssClkstsSpec>;
#[doc = "MCANSS clock stop status register to indicate status of clock stop mechanism"]
pub mod mcanss_clksts;
#[doc = "MCANSS_DMA0_CTL (rw) register accessor: MCANSS fixed DMA0 control and configuration register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_dma0_ctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_dma0_ctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_dma0_ctl`]
module"]
#[doc(alias = "MCANSS_DMA0_CTL")]
pub type McanssDma0Ctl = crate::Reg<mcanss_dma0_ctl::McanssDma0CtlSpec>;
#[doc = "MCANSS fixed DMA0 control and configuration register"]
pub mod mcanss_dma0_ctl;
#[doc = "MCANSS_DMA1_CTL (rw) register accessor: MCANSS fixed DMA1 control and configuration register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_dma1_ctl::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_dma1_ctl::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcanss_dma1_ctl`]
module"]
#[doc(alias = "MCANSS_DMA1_CTL")]
pub type McanssDma1Ctl = crate::Reg<mcanss_dma1_ctl::McanssDma1CtlSpec>;
#[doc = "MCANSS fixed DMA1 control and configuration register"]
pub mod mcanss_dma1_ctl;
#[doc = "RXDMA_TTO_FE0_BA (rw) register accessor: Rx buffer (index x) base address. $lt;Internal: Absolute address within MCAN IP: 0x7938$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE001 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxdma_tto_fe0_ba::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxdma_tto_fe0_ba::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxdma_tto_fe0_ba`]
module"]
#[doc(alias = "RXDMA_TTO_FE0_BA")]
pub type RxdmaTtoFe0Ba = crate::Reg<rxdma_tto_fe0_ba::RxdmaTtoFe0BaSpec>;
#[doc = "Rx buffer (index x) base address. $lt;Internal: Absolute address within MCAN IP: 0x7938$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE001 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits."]
pub mod rxdma_tto_fe0_ba;
#[doc = "RXDMA_TTO_FE1_BA (rw) register accessor: Rx buffer (index x+1) base address $lt;Internal: Absolute address within MCAN IP: 0x7948$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE010 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxdma_tto_fe1_ba::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxdma_tto_fe1_ba::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxdma_tto_fe1_ba`]
module"]
#[doc(alias = "RXDMA_TTO_FE1_BA")]
pub type RxdmaTtoFe1Ba = crate::Reg<rxdma_tto_fe1_ba::RxdmaTtoFe1BaSpec>;
#[doc = "Rx buffer (index x+1) base address $lt;Internal: Absolute address within MCAN IP: 0x7948$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE010 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits."]
pub mod rxdma_tto_fe1_ba;
#[doc = "RXDMA_TTO_NDAT1 (r) register accessor: Rx Buffer two-to-one DMA mode, hardware NDAT1 value register. The address of this register is programmed as the DMA source address register for moving NDAT1 value during DMA operation. This register is automatically updated on the fly depending on FE001/FE010 (Rxbuf(x)/Rxbuf(x+1)) ongoing transfer.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxdma_tto_ndat1::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rxdma_tto_ndat1`]
module"]
#[doc(alias = "RXDMA_TTO_NDAT1")]
pub type RxdmaTtoNdat1 = crate::Reg<rxdma_tto_ndat1::RxdmaTtoNdat1Spec>;
#[doc = "Rx Buffer two-to-one DMA mode, hardware NDAT1 value register. The address of this register is programmed as the DMA source address register for moving NDAT1 value during DMA operation. This register is automatically updated on the fly depending on FE001/FE010 (Rxbuf(x)/Rxbuf(x+1)) ongoing transfer."]
pub mod rxdma_tto_ndat1;
