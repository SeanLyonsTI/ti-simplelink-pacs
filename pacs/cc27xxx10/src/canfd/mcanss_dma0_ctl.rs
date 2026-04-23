#[doc = "Register `MCANSS_DMA0_CTL` reader"]
pub type R = crate::R<McanssDma0CtlSpec>;
#[doc = "Register `MCANSS_DMA0_CTL` writer"]
pub type W = crate::W<McanssDma0CtlSpec>;
#[doc = "DMA_TRIG_EN is used to enable/disable MCAN RX, TX triggers to MCANSS fixed DMA channel. $lt;Note to design$gt; check if this bit is needed depending on if similar functionality is enabled in the EXT_DMA aperture.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaTrigEn {
    #[doc = "1: MCANSS fixed DMA channel trigger is enabled."]
    Enable = 1,
    #[doc = "0: MCANSS fixed DMA channel trigger is disabled."]
    Disable = 0,
}
impl From<DmaTrigEn> for bool {
    #[inline(always)]
    fn from(variant: DmaTrigEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_TRIG_EN` reader - DMA_TRIG_EN is used to enable/disable MCAN RX, TX triggers to MCANSS fixed DMA channel. $lt;Note to design$gt; check if this bit is needed depending on if similar functionality is enabled in the EXT_DMA aperture."]
pub type DmaTrigEnR = crate::BitReader<DmaTrigEn>;
impl DmaTrigEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaTrigEn {
        match self.bits {
            true => DmaTrigEn::Enable,
            false => DmaTrigEn::Disable,
        }
    }
    #[doc = "MCANSS fixed DMA channel trigger is enabled."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DmaTrigEn::Enable
    }
    #[doc = "MCANSS fixed DMA channel trigger is disabled."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DmaTrigEn::Disable
    }
}
#[doc = "Field `DMA_TRIG_EN` writer - DMA_TRIG_EN is used to enable/disable MCAN RX, TX triggers to MCANSS fixed DMA channel. $lt;Note to design$gt; check if this bit is needed depending on if similar functionality is enabled in the EXT_DMA aperture."]
pub type DmaTrigEnW<'a, REG> = crate::BitWriter<'a, REG, DmaTrigEn>;
impl<'a, REG> DmaTrigEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "MCANSS fixed DMA channel trigger is enabled."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(DmaTrigEn::Enable)
    }
    #[doc = "MCANSS fixed DMA channel trigger is disabled."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(DmaTrigEn::Disable)
    }
}
#[doc = "DMA trigger select bits used to select between MCAN TX one-to-one mapping, MCAN TX multi-to-one round robin mapping and MCAN Rx one-to-one mapping options\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DmaTrigSel {
    #[doc = "3: Rx buffer two-to-one DMA trigger"]
    RxTtoTrig = 3,
    #[doc = "2: MCAN RX Buffer one-to-one Tx BRP (buffer request pending) trigger to DMA channel select"]
    RxOtoTrig = 2,
    #[doc = "1: MCAN TX Buffer multi-to-one round robin, Tx BRP (buffer request pending) triggers to DMA channel select"]
    TxMtoTrig = 1,
    #[doc = "0: MCAN TX Buffer one-to-one Tx BRP (buffer request pending) trigger to DMA channel select"]
    TxOtoTrig = 0,
}
impl From<DmaTrigSel> for u8 {
    #[inline(always)]
    fn from(variant: DmaTrigSel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DmaTrigSel {
    type Ux = u8;
}
impl crate::IsEnum for DmaTrigSel {}
#[doc = "Field `DMA_TRIG_SEL` reader - DMA trigger select bits used to select between MCAN TX one-to-one mapping, MCAN TX multi-to-one round robin mapping and MCAN Rx one-to-one mapping options"]
pub type DmaTrigSelR = crate::FieldReader<DmaTrigSel>;
impl DmaTrigSelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaTrigSel {
        match self.bits {
            3 => DmaTrigSel::RxTtoTrig,
            2 => DmaTrigSel::RxOtoTrig,
            1 => DmaTrigSel::TxMtoTrig,
            0 => DmaTrigSel::TxOtoTrig,
            _ => unreachable!(),
        }
    }
    #[doc = "Rx buffer two-to-one DMA trigger"]
    #[inline(always)]
    pub fn is_rx_tto_trig(&self) -> bool {
        *self == DmaTrigSel::RxTtoTrig
    }
    #[doc = "MCAN RX Buffer one-to-one Tx BRP (buffer request pending) trigger to DMA channel select"]
    #[inline(always)]
    pub fn is_rx_oto_trig(&self) -> bool {
        *self == DmaTrigSel::RxOtoTrig
    }
    #[doc = "MCAN TX Buffer multi-to-one round robin, Tx BRP (buffer request pending) triggers to DMA channel select"]
    #[inline(always)]
    pub fn is_tx_mto_trig(&self) -> bool {
        *self == DmaTrigSel::TxMtoTrig
    }
    #[doc = "MCAN TX Buffer one-to-one Tx BRP (buffer request pending) trigger to DMA channel select"]
    #[inline(always)]
    pub fn is_tx_oto_trig(&self) -> bool {
        *self == DmaTrigSel::TxOtoTrig
    }
}
#[doc = "Field `DMA_TRIG_SEL` writer - DMA trigger select bits used to select between MCAN TX one-to-one mapping, MCAN TX multi-to-one round robin mapping and MCAN Rx one-to-one mapping options"]
pub type DmaTrigSelW<'a, REG> = crate::FieldWriter<'a, REG, 2, DmaTrigSel, crate::Safe>;
impl<'a, REG> DmaTrigSelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Rx buffer two-to-one DMA trigger"]
    #[inline(always)]
    pub fn rx_tto_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DmaTrigSel::RxTtoTrig)
    }
    #[doc = "MCAN RX Buffer one-to-one Tx BRP (buffer request pending) trigger to DMA channel select"]
    #[inline(always)]
    pub fn rx_oto_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DmaTrigSel::RxOtoTrig)
    }
    #[doc = "MCAN TX Buffer multi-to-one round robin, Tx BRP (buffer request pending) triggers to DMA channel select"]
    #[inline(always)]
    pub fn tx_mto_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DmaTrigSel::TxMtoTrig)
    }
    #[doc = "MCAN TX Buffer one-to-one Tx BRP (buffer request pending) trigger to DMA channel select"]
    #[inline(always)]
    pub fn tx_oto_trig(self) -> &'a mut crate::W<REG> {
        self.variant(DmaTrigSel::TxOtoTrig)
    }
}
#[doc = "TX_BRP_OTO_SEL is used to select the MCAN TX buffer request pending (BRP) signal mapped to trigger fixed MCANSS DMA channel trigger\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TxBrpOtoSel {
    #[doc = "31: TX Buffer Request Pending 31"]
    TxBrp31 = 31,
    #[doc = "30: TX Buffer Request Pending 30"]
    TxBrp30 = 30,
    #[doc = "29: TX Buffer Request Pending 29"]
    TxBrp29 = 29,
    #[doc = "28: TX Buffer Request Pending 28"]
    TxBrp28 = 28,
    #[doc = "27: TX Buffer Request Pending 27"]
    TxBrp27 = 27,
    #[doc = "26: TX Buffer Request Pending 26"]
    TxBrp26 = 26,
    #[doc = "25: TX Buffer Request Pending 25"]
    TxBrp25 = 25,
    #[doc = "24: TX Buffer Request Pending 24"]
    TxBrp24 = 24,
    #[doc = "23: TX Buffer Request Pending 23"]
    TxBrp23 = 23,
    #[doc = "22: TX Buffer Request Pending 22"]
    TxBrp22 = 22,
    #[doc = "21: TX Buffer Request Pending 21"]
    TxBrp21 = 21,
    #[doc = "20: TX Buffer Request Pending 20"]
    TxBrp20 = 20,
    #[doc = "19: TX Buffer Request Pending 19"]
    TxBrp19 = 19,
    #[doc = "18: TX Buffer Request Pending 18"]
    TxBrp18 = 18,
    #[doc = "17: TX Buffer Request Pending 17"]
    TxBrp17 = 17,
    #[doc = "16: TX Buffer Request Pending 16"]
    TxBrp16 = 16,
    #[doc = "15: TX Buffer Request Pending 15"]
    TxBrp15 = 15,
    #[doc = "14: TX Buffer Request Pending 14"]
    TxBrp14 = 14,
    #[doc = "13: TX Buffer Request Pending 13"]
    TxBrp13 = 13,
    #[doc = "12: TX Buffer Request Pending 12"]
    TxBrp12 = 12,
    #[doc = "11: TX Buffer Request Pending 11"]
    TxBrp11 = 11,
    #[doc = "10: TX Buffer Request Pending 10"]
    TxBrp10 = 10,
    #[doc = "9: TX Buffer Request Pending 9"]
    TxBrp9 = 9,
    #[doc = "8: TX Buffer Request Pending 8"]
    TxBrp8 = 8,
    #[doc = "7: TX Buffer Request Pending 7"]
    TxBrp7 = 7,
    #[doc = "6: TX Buffer Request Pending 6"]
    TxBrp6 = 6,
    #[doc = "5: TX Buffer Request Pending 5"]
    TxBrp5 = 5,
    #[doc = "4: TX Buffer Request Pending 4"]
    TxBrp4 = 4,
    #[doc = "3: TX Buffer Request Pending 3"]
    TxBrp3 = 3,
    #[doc = "2: TX Buffer Request Pending 2"]
    TxBrp2 = 2,
    #[doc = "1: TX Buffer Request Pending 1"]
    TxBrp1 = 1,
    #[doc = "0: TX Buffer Request Pending 0"]
    TxBrp0 = 0,
}
impl From<TxBrpOtoSel> for u8 {
    #[inline(always)]
    fn from(variant: TxBrpOtoSel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxBrpOtoSel {
    type Ux = u8;
}
impl crate::IsEnum for TxBrpOtoSel {}
#[doc = "Field `TX_BRP_OTO_SEL` reader - TX_BRP_OTO_SEL is used to select the MCAN TX buffer request pending (BRP) signal mapped to trigger fixed MCANSS DMA channel trigger"]
pub type TxBrpOtoSelR = crate::FieldReader<TxBrpOtoSel>;
impl TxBrpOtoSelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TxBrpOtoSel {
        match self.bits {
            31 => TxBrpOtoSel::TxBrp31,
            30 => TxBrpOtoSel::TxBrp30,
            29 => TxBrpOtoSel::TxBrp29,
            28 => TxBrpOtoSel::TxBrp28,
            27 => TxBrpOtoSel::TxBrp27,
            26 => TxBrpOtoSel::TxBrp26,
            25 => TxBrpOtoSel::TxBrp25,
            24 => TxBrpOtoSel::TxBrp24,
            23 => TxBrpOtoSel::TxBrp23,
            22 => TxBrpOtoSel::TxBrp22,
            21 => TxBrpOtoSel::TxBrp21,
            20 => TxBrpOtoSel::TxBrp20,
            19 => TxBrpOtoSel::TxBrp19,
            18 => TxBrpOtoSel::TxBrp18,
            17 => TxBrpOtoSel::TxBrp17,
            16 => TxBrpOtoSel::TxBrp16,
            15 => TxBrpOtoSel::TxBrp15,
            14 => TxBrpOtoSel::TxBrp14,
            13 => TxBrpOtoSel::TxBrp13,
            12 => TxBrpOtoSel::TxBrp12,
            11 => TxBrpOtoSel::TxBrp11,
            10 => TxBrpOtoSel::TxBrp10,
            9 => TxBrpOtoSel::TxBrp9,
            8 => TxBrpOtoSel::TxBrp8,
            7 => TxBrpOtoSel::TxBrp7,
            6 => TxBrpOtoSel::TxBrp6,
            5 => TxBrpOtoSel::TxBrp5,
            4 => TxBrpOtoSel::TxBrp4,
            3 => TxBrpOtoSel::TxBrp3,
            2 => TxBrpOtoSel::TxBrp2,
            1 => TxBrpOtoSel::TxBrp1,
            0 => TxBrpOtoSel::TxBrp0,
            _ => unreachable!(),
        }
    }
    #[doc = "TX Buffer Request Pending 31"]
    #[inline(always)]
    pub fn is_tx_brp_31(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp31
    }
    #[doc = "TX Buffer Request Pending 30"]
    #[inline(always)]
    pub fn is_tx_brp_30(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp30
    }
    #[doc = "TX Buffer Request Pending 29"]
    #[inline(always)]
    pub fn is_tx_brp_29(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp29
    }
    #[doc = "TX Buffer Request Pending 28"]
    #[inline(always)]
    pub fn is_tx_brp_28(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp28
    }
    #[doc = "TX Buffer Request Pending 27"]
    #[inline(always)]
    pub fn is_tx_brp_27(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp27
    }
    #[doc = "TX Buffer Request Pending 26"]
    #[inline(always)]
    pub fn is_tx_brp_26(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp26
    }
    #[doc = "TX Buffer Request Pending 25"]
    #[inline(always)]
    pub fn is_tx_brp_25(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp25
    }
    #[doc = "TX Buffer Request Pending 24"]
    #[inline(always)]
    pub fn is_tx_brp_24(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp24
    }
    #[doc = "TX Buffer Request Pending 23"]
    #[inline(always)]
    pub fn is_tx_brp_23(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp23
    }
    #[doc = "TX Buffer Request Pending 22"]
    #[inline(always)]
    pub fn is_tx_brp_22(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp22
    }
    #[doc = "TX Buffer Request Pending 21"]
    #[inline(always)]
    pub fn is_tx_brp_21(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp21
    }
    #[doc = "TX Buffer Request Pending 20"]
    #[inline(always)]
    pub fn is_tx_brp_20(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp20
    }
    #[doc = "TX Buffer Request Pending 19"]
    #[inline(always)]
    pub fn is_tx_brp_19(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp19
    }
    #[doc = "TX Buffer Request Pending 18"]
    #[inline(always)]
    pub fn is_tx_brp_18(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp18
    }
    #[doc = "TX Buffer Request Pending 17"]
    #[inline(always)]
    pub fn is_tx_brp_17(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp17
    }
    #[doc = "TX Buffer Request Pending 16"]
    #[inline(always)]
    pub fn is_tx_brp_16(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp16
    }
    #[doc = "TX Buffer Request Pending 15"]
    #[inline(always)]
    pub fn is_tx_brp_15(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp15
    }
    #[doc = "TX Buffer Request Pending 14"]
    #[inline(always)]
    pub fn is_tx_brp_14(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp14
    }
    #[doc = "TX Buffer Request Pending 13"]
    #[inline(always)]
    pub fn is_tx_brp_13(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp13
    }
    #[doc = "TX Buffer Request Pending 12"]
    #[inline(always)]
    pub fn is_tx_brp_12(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp12
    }
    #[doc = "TX Buffer Request Pending 11"]
    #[inline(always)]
    pub fn is_tx_brp_11(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp11
    }
    #[doc = "TX Buffer Request Pending 10"]
    #[inline(always)]
    pub fn is_tx_brp_10(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp10
    }
    #[doc = "TX Buffer Request Pending 9"]
    #[inline(always)]
    pub fn is_tx_brp_9(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp9
    }
    #[doc = "TX Buffer Request Pending 8"]
    #[inline(always)]
    pub fn is_tx_brp_8(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp8
    }
    #[doc = "TX Buffer Request Pending 7"]
    #[inline(always)]
    pub fn is_tx_brp_7(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp7
    }
    #[doc = "TX Buffer Request Pending 6"]
    #[inline(always)]
    pub fn is_tx_brp_6(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp6
    }
    #[doc = "TX Buffer Request Pending 5"]
    #[inline(always)]
    pub fn is_tx_brp_5(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp5
    }
    #[doc = "TX Buffer Request Pending 4"]
    #[inline(always)]
    pub fn is_tx_brp_4(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp4
    }
    #[doc = "TX Buffer Request Pending 3"]
    #[inline(always)]
    pub fn is_tx_brp_3(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp3
    }
    #[doc = "TX Buffer Request Pending 2"]
    #[inline(always)]
    pub fn is_tx_brp_2(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp2
    }
    #[doc = "TX Buffer Request Pending 1"]
    #[inline(always)]
    pub fn is_tx_brp_1(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp1
    }
    #[doc = "TX Buffer Request Pending 0"]
    #[inline(always)]
    pub fn is_tx_brp_0(&self) -> bool {
        *self == TxBrpOtoSel::TxBrp0
    }
}
#[doc = "Field `TX_BRP_OTO_SEL` writer - TX_BRP_OTO_SEL is used to select the MCAN TX buffer request pending (BRP) signal mapped to trigger fixed MCANSS DMA channel trigger"]
pub type TxBrpOtoSelW<'a, REG> = crate::FieldWriter<'a, REG, 5, TxBrpOtoSel, crate::Safe>;
impl<'a, REG> TxBrpOtoSelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "TX Buffer Request Pending 31"]
    #[inline(always)]
    pub fn tx_brp_31(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp31)
    }
    #[doc = "TX Buffer Request Pending 30"]
    #[inline(always)]
    pub fn tx_brp_30(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp30)
    }
    #[doc = "TX Buffer Request Pending 29"]
    #[inline(always)]
    pub fn tx_brp_29(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp29)
    }
    #[doc = "TX Buffer Request Pending 28"]
    #[inline(always)]
    pub fn tx_brp_28(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp28)
    }
    #[doc = "TX Buffer Request Pending 27"]
    #[inline(always)]
    pub fn tx_brp_27(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp27)
    }
    #[doc = "TX Buffer Request Pending 26"]
    #[inline(always)]
    pub fn tx_brp_26(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp26)
    }
    #[doc = "TX Buffer Request Pending 25"]
    #[inline(always)]
    pub fn tx_brp_25(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp25)
    }
    #[doc = "TX Buffer Request Pending 24"]
    #[inline(always)]
    pub fn tx_brp_24(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp24)
    }
    #[doc = "TX Buffer Request Pending 23"]
    #[inline(always)]
    pub fn tx_brp_23(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp23)
    }
    #[doc = "TX Buffer Request Pending 22"]
    #[inline(always)]
    pub fn tx_brp_22(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp22)
    }
    #[doc = "TX Buffer Request Pending 21"]
    #[inline(always)]
    pub fn tx_brp_21(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp21)
    }
    #[doc = "TX Buffer Request Pending 20"]
    #[inline(always)]
    pub fn tx_brp_20(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp20)
    }
    #[doc = "TX Buffer Request Pending 19"]
    #[inline(always)]
    pub fn tx_brp_19(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp19)
    }
    #[doc = "TX Buffer Request Pending 18"]
    #[inline(always)]
    pub fn tx_brp_18(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp18)
    }
    #[doc = "TX Buffer Request Pending 17"]
    #[inline(always)]
    pub fn tx_brp_17(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp17)
    }
    #[doc = "TX Buffer Request Pending 16"]
    #[inline(always)]
    pub fn tx_brp_16(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp16)
    }
    #[doc = "TX Buffer Request Pending 15"]
    #[inline(always)]
    pub fn tx_brp_15(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp15)
    }
    #[doc = "TX Buffer Request Pending 14"]
    #[inline(always)]
    pub fn tx_brp_14(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp14)
    }
    #[doc = "TX Buffer Request Pending 13"]
    #[inline(always)]
    pub fn tx_brp_13(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp13)
    }
    #[doc = "TX Buffer Request Pending 12"]
    #[inline(always)]
    pub fn tx_brp_12(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp12)
    }
    #[doc = "TX Buffer Request Pending 11"]
    #[inline(always)]
    pub fn tx_brp_11(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp11)
    }
    #[doc = "TX Buffer Request Pending 10"]
    #[inline(always)]
    pub fn tx_brp_10(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp10)
    }
    #[doc = "TX Buffer Request Pending 9"]
    #[inline(always)]
    pub fn tx_brp_9(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp9)
    }
    #[doc = "TX Buffer Request Pending 8"]
    #[inline(always)]
    pub fn tx_brp_8(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp8)
    }
    #[doc = "TX Buffer Request Pending 7"]
    #[inline(always)]
    pub fn tx_brp_7(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp7)
    }
    #[doc = "TX Buffer Request Pending 6"]
    #[inline(always)]
    pub fn tx_brp_6(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp6)
    }
    #[doc = "TX Buffer Request Pending 5"]
    #[inline(always)]
    pub fn tx_brp_5(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp5)
    }
    #[doc = "TX Buffer Request Pending 4"]
    #[inline(always)]
    pub fn tx_brp_4(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp4)
    }
    #[doc = "TX Buffer Request Pending 3"]
    #[inline(always)]
    pub fn tx_brp_3(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp3)
    }
    #[doc = "TX Buffer Request Pending 2"]
    #[inline(always)]
    pub fn tx_brp_2(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp2)
    }
    #[doc = "TX Buffer Request Pending 1"]
    #[inline(always)]
    pub fn tx_brp_1(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp1)
    }
    #[doc = "TX Buffer Request Pending 0"]
    #[inline(always)]
    pub fn tx_brp_0(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpOtoSel::TxBrp0)
    }
}
#[doc = "TX_BRP_MTO_OFFST selects the Tx buffer offset number for the multi-to-one round robin DMA trigger mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TxBrpMtoOffst {
    #[doc = "31: TX Buffer Request Pending 31"]
    TxBrp31 = 31,
    #[doc = "30: TX Buffer Request Pending 30"]
    TxBrp30 = 30,
    #[doc = "29: TX Buffer Request Pending 29"]
    TxBrp29 = 29,
    #[doc = "28: TX Buffer Request Pending 28"]
    TxBrp28 = 28,
    #[doc = "27: TX Buffer Request Pending 27"]
    TxBrp27 = 27,
    #[doc = "26: TX Buffer Request Pending 26"]
    TxBrp26 = 26,
    #[doc = "25: TX Buffer Request Pending 25"]
    TxBrp25 = 25,
    #[doc = "24: TX Buffer Request Pending 24"]
    TxBrp24 = 24,
    #[doc = "23: TX Buffer Request Pending 23"]
    TxBrp23 = 23,
    #[doc = "22: TX Buffer Request Pending 22"]
    TxBrp22 = 22,
    #[doc = "21: TX Buffer Request Pending 21"]
    TxBrp21 = 21,
    #[doc = "20: TX Buffer Request Pending 20"]
    TxBrp20 = 20,
    #[doc = "19: TX Buffer Request Pending 19"]
    TxBrp19 = 19,
    #[doc = "18: TX Buffer Request Pending 18"]
    TxBrp18 = 18,
    #[doc = "17: TX Buffer Request Pending 17"]
    TxBrp17 = 17,
    #[doc = "16: TX Buffer Request Pending 16"]
    TxBrp16 = 16,
    #[doc = "15: TX Buffer Request Pending 15"]
    TxBrp15 = 15,
    #[doc = "14: TX Buffer Request Pending 14"]
    TxBrp14 = 14,
    #[doc = "13: TX Buffer Request Pending 13"]
    TxBrp13 = 13,
    #[doc = "12: TX Buffer Request Pending 12"]
    TxBrp12 = 12,
    #[doc = "11: TX Buffer Request Pending 11"]
    TxBrp11 = 11,
    #[doc = "10: TX Buffer Request Pending 10"]
    TxBrp10 = 10,
    #[doc = "9: TX Buffer Request Pending 9"]
    TxBrp9 = 9,
    #[doc = "8: TX Buffer Request Pending 8"]
    TxBrp8 = 8,
    #[doc = "7: TX Buffer Request Pending 7"]
    TxBrp7 = 7,
    #[doc = "6: TX Buffer Request Pending 6"]
    TxBrp6 = 6,
    #[doc = "5: TX Buffer Request Pending 5"]
    TxBrp5 = 5,
    #[doc = "4: TX Buffer Request Pending 4"]
    TxBrp4 = 4,
    #[doc = "3: TX Buffer Request Pending 3"]
    TxBrp3 = 3,
    #[doc = "2: TX Buffer Request Pending 2"]
    TxBrp2 = 2,
    #[doc = "1: TX Buffer Request Pending 1"]
    TxBrp1 = 1,
    #[doc = "0: TX Buffer Request Pending 0"]
    TxBrp0 = 0,
}
impl From<TxBrpMtoOffst> for u8 {
    #[inline(always)]
    fn from(variant: TxBrpMtoOffst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxBrpMtoOffst {
    type Ux = u8;
}
impl crate::IsEnum for TxBrpMtoOffst {}
#[doc = "Field `TX_BRP_MTO_OFFST` reader - TX_BRP_MTO_OFFST selects the Tx buffer offset number for the multi-to-one round robin DMA trigger mode."]
pub type TxBrpMtoOffstR = crate::FieldReader<TxBrpMtoOffst>;
impl TxBrpMtoOffstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TxBrpMtoOffst {
        match self.bits {
            31 => TxBrpMtoOffst::TxBrp31,
            30 => TxBrpMtoOffst::TxBrp30,
            29 => TxBrpMtoOffst::TxBrp29,
            28 => TxBrpMtoOffst::TxBrp28,
            27 => TxBrpMtoOffst::TxBrp27,
            26 => TxBrpMtoOffst::TxBrp26,
            25 => TxBrpMtoOffst::TxBrp25,
            24 => TxBrpMtoOffst::TxBrp24,
            23 => TxBrpMtoOffst::TxBrp23,
            22 => TxBrpMtoOffst::TxBrp22,
            21 => TxBrpMtoOffst::TxBrp21,
            20 => TxBrpMtoOffst::TxBrp20,
            19 => TxBrpMtoOffst::TxBrp19,
            18 => TxBrpMtoOffst::TxBrp18,
            17 => TxBrpMtoOffst::TxBrp17,
            16 => TxBrpMtoOffst::TxBrp16,
            15 => TxBrpMtoOffst::TxBrp15,
            14 => TxBrpMtoOffst::TxBrp14,
            13 => TxBrpMtoOffst::TxBrp13,
            12 => TxBrpMtoOffst::TxBrp12,
            11 => TxBrpMtoOffst::TxBrp11,
            10 => TxBrpMtoOffst::TxBrp10,
            9 => TxBrpMtoOffst::TxBrp9,
            8 => TxBrpMtoOffst::TxBrp8,
            7 => TxBrpMtoOffst::TxBrp7,
            6 => TxBrpMtoOffst::TxBrp6,
            5 => TxBrpMtoOffst::TxBrp5,
            4 => TxBrpMtoOffst::TxBrp4,
            3 => TxBrpMtoOffst::TxBrp3,
            2 => TxBrpMtoOffst::TxBrp2,
            1 => TxBrpMtoOffst::TxBrp1,
            0 => TxBrpMtoOffst::TxBrp0,
            _ => unreachable!(),
        }
    }
    #[doc = "TX Buffer Request Pending 31"]
    #[inline(always)]
    pub fn is_tx_brp_31(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp31
    }
    #[doc = "TX Buffer Request Pending 30"]
    #[inline(always)]
    pub fn is_tx_brp_30(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp30
    }
    #[doc = "TX Buffer Request Pending 29"]
    #[inline(always)]
    pub fn is_tx_brp_29(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp29
    }
    #[doc = "TX Buffer Request Pending 28"]
    #[inline(always)]
    pub fn is_tx_brp_28(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp28
    }
    #[doc = "TX Buffer Request Pending 27"]
    #[inline(always)]
    pub fn is_tx_brp_27(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp27
    }
    #[doc = "TX Buffer Request Pending 26"]
    #[inline(always)]
    pub fn is_tx_brp_26(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp26
    }
    #[doc = "TX Buffer Request Pending 25"]
    #[inline(always)]
    pub fn is_tx_brp_25(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp25
    }
    #[doc = "TX Buffer Request Pending 24"]
    #[inline(always)]
    pub fn is_tx_brp_24(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp24
    }
    #[doc = "TX Buffer Request Pending 23"]
    #[inline(always)]
    pub fn is_tx_brp_23(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp23
    }
    #[doc = "TX Buffer Request Pending 22"]
    #[inline(always)]
    pub fn is_tx_brp_22(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp22
    }
    #[doc = "TX Buffer Request Pending 21"]
    #[inline(always)]
    pub fn is_tx_brp_21(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp21
    }
    #[doc = "TX Buffer Request Pending 20"]
    #[inline(always)]
    pub fn is_tx_brp_20(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp20
    }
    #[doc = "TX Buffer Request Pending 19"]
    #[inline(always)]
    pub fn is_tx_brp_19(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp19
    }
    #[doc = "TX Buffer Request Pending 18"]
    #[inline(always)]
    pub fn is_tx_brp_18(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp18
    }
    #[doc = "TX Buffer Request Pending 17"]
    #[inline(always)]
    pub fn is_tx_brp_17(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp17
    }
    #[doc = "TX Buffer Request Pending 16"]
    #[inline(always)]
    pub fn is_tx_brp_16(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp16
    }
    #[doc = "TX Buffer Request Pending 15"]
    #[inline(always)]
    pub fn is_tx_brp_15(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp15
    }
    #[doc = "TX Buffer Request Pending 14"]
    #[inline(always)]
    pub fn is_tx_brp_14(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp14
    }
    #[doc = "TX Buffer Request Pending 13"]
    #[inline(always)]
    pub fn is_tx_brp_13(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp13
    }
    #[doc = "TX Buffer Request Pending 12"]
    #[inline(always)]
    pub fn is_tx_brp_12(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp12
    }
    #[doc = "TX Buffer Request Pending 11"]
    #[inline(always)]
    pub fn is_tx_brp_11(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp11
    }
    #[doc = "TX Buffer Request Pending 10"]
    #[inline(always)]
    pub fn is_tx_brp_10(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp10
    }
    #[doc = "TX Buffer Request Pending 9"]
    #[inline(always)]
    pub fn is_tx_brp_9(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp9
    }
    #[doc = "TX Buffer Request Pending 8"]
    #[inline(always)]
    pub fn is_tx_brp_8(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp8
    }
    #[doc = "TX Buffer Request Pending 7"]
    #[inline(always)]
    pub fn is_tx_brp_7(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp7
    }
    #[doc = "TX Buffer Request Pending 6"]
    #[inline(always)]
    pub fn is_tx_brp_6(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp6
    }
    #[doc = "TX Buffer Request Pending 5"]
    #[inline(always)]
    pub fn is_tx_brp_5(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp5
    }
    #[doc = "TX Buffer Request Pending 4"]
    #[inline(always)]
    pub fn is_tx_brp_4(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp4
    }
    #[doc = "TX Buffer Request Pending 3"]
    #[inline(always)]
    pub fn is_tx_brp_3(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp3
    }
    #[doc = "TX Buffer Request Pending 2"]
    #[inline(always)]
    pub fn is_tx_brp_2(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp2
    }
    #[doc = "TX Buffer Request Pending 1"]
    #[inline(always)]
    pub fn is_tx_brp_1(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp1
    }
    #[doc = "TX Buffer Request Pending 0"]
    #[inline(always)]
    pub fn is_tx_brp_0(&self) -> bool {
        *self == TxBrpMtoOffst::TxBrp0
    }
}
#[doc = "Field `TX_BRP_MTO_OFFST` writer - TX_BRP_MTO_OFFST selects the Tx buffer offset number for the multi-to-one round robin DMA trigger mode."]
pub type TxBrpMtoOffstW<'a, REG> = crate::FieldWriter<'a, REG, 5, TxBrpMtoOffst, crate::Safe>;
impl<'a, REG> TxBrpMtoOffstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "TX Buffer Request Pending 31"]
    #[inline(always)]
    pub fn tx_brp_31(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp31)
    }
    #[doc = "TX Buffer Request Pending 30"]
    #[inline(always)]
    pub fn tx_brp_30(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp30)
    }
    #[doc = "TX Buffer Request Pending 29"]
    #[inline(always)]
    pub fn tx_brp_29(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp29)
    }
    #[doc = "TX Buffer Request Pending 28"]
    #[inline(always)]
    pub fn tx_brp_28(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp28)
    }
    #[doc = "TX Buffer Request Pending 27"]
    #[inline(always)]
    pub fn tx_brp_27(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp27)
    }
    #[doc = "TX Buffer Request Pending 26"]
    #[inline(always)]
    pub fn tx_brp_26(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp26)
    }
    #[doc = "TX Buffer Request Pending 25"]
    #[inline(always)]
    pub fn tx_brp_25(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp25)
    }
    #[doc = "TX Buffer Request Pending 24"]
    #[inline(always)]
    pub fn tx_brp_24(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp24)
    }
    #[doc = "TX Buffer Request Pending 23"]
    #[inline(always)]
    pub fn tx_brp_23(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp23)
    }
    #[doc = "TX Buffer Request Pending 22"]
    #[inline(always)]
    pub fn tx_brp_22(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp22)
    }
    #[doc = "TX Buffer Request Pending 21"]
    #[inline(always)]
    pub fn tx_brp_21(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp21)
    }
    #[doc = "TX Buffer Request Pending 20"]
    #[inline(always)]
    pub fn tx_brp_20(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp20)
    }
    #[doc = "TX Buffer Request Pending 19"]
    #[inline(always)]
    pub fn tx_brp_19(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp19)
    }
    #[doc = "TX Buffer Request Pending 18"]
    #[inline(always)]
    pub fn tx_brp_18(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp18)
    }
    #[doc = "TX Buffer Request Pending 17"]
    #[inline(always)]
    pub fn tx_brp_17(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp17)
    }
    #[doc = "TX Buffer Request Pending 16"]
    #[inline(always)]
    pub fn tx_brp_16(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp16)
    }
    #[doc = "TX Buffer Request Pending 15"]
    #[inline(always)]
    pub fn tx_brp_15(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp15)
    }
    #[doc = "TX Buffer Request Pending 14"]
    #[inline(always)]
    pub fn tx_brp_14(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp14)
    }
    #[doc = "TX Buffer Request Pending 13"]
    #[inline(always)]
    pub fn tx_brp_13(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp13)
    }
    #[doc = "TX Buffer Request Pending 12"]
    #[inline(always)]
    pub fn tx_brp_12(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp12)
    }
    #[doc = "TX Buffer Request Pending 11"]
    #[inline(always)]
    pub fn tx_brp_11(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp11)
    }
    #[doc = "TX Buffer Request Pending 10"]
    #[inline(always)]
    pub fn tx_brp_10(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp10)
    }
    #[doc = "TX Buffer Request Pending 9"]
    #[inline(always)]
    pub fn tx_brp_9(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp9)
    }
    #[doc = "TX Buffer Request Pending 8"]
    #[inline(always)]
    pub fn tx_brp_8(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp8)
    }
    #[doc = "TX Buffer Request Pending 7"]
    #[inline(always)]
    pub fn tx_brp_7(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp7)
    }
    #[doc = "TX Buffer Request Pending 6"]
    #[inline(always)]
    pub fn tx_brp_6(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp6)
    }
    #[doc = "TX Buffer Request Pending 5"]
    #[inline(always)]
    pub fn tx_brp_5(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp5)
    }
    #[doc = "TX Buffer Request Pending 4"]
    #[inline(always)]
    pub fn tx_brp_4(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp4)
    }
    #[doc = "TX Buffer Request Pending 3"]
    #[inline(always)]
    pub fn tx_brp_3(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp3)
    }
    #[doc = "TX Buffer Request Pending 2"]
    #[inline(always)]
    pub fn tx_brp_2(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp2)
    }
    #[doc = "TX Buffer Request Pending 1"]
    #[inline(always)]
    pub fn tx_brp_1(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp1)
    }
    #[doc = "TX Buffer Request Pending 0"]
    #[inline(always)]
    pub fn tx_brp_0(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoOffst::TxBrp0)
    }
}
#[doc = "Number of TX buffer request pending (BRP) signals for multi-to-one DMA trigger mapping sequence, starting from the buffer offset number selected by TX_BRP_MTO_OFFST bits\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TxBrpMtoNum {
    #[doc = "32: Max number for TX BRP multi-to-one DMA trigger mapping sequence is 32"]
    Max = 32,
    #[doc = "2: Min number for TX BRP multi-to-one DMA trigger mapping sequence is 2"]
    Min = 2,
}
impl From<TxBrpMtoNum> for u8 {
    #[inline(always)]
    fn from(variant: TxBrpMtoNum) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxBrpMtoNum {
    type Ux = u8;
}
impl crate::IsEnum for TxBrpMtoNum {}
#[doc = "Field `TX_BRP_MTO_NUM` reader - Number of TX buffer request pending (BRP) signals for multi-to-one DMA trigger mapping sequence, starting from the buffer offset number selected by TX_BRP_MTO_OFFST bits"]
pub type TxBrpMtoNumR = crate::FieldReader<TxBrpMtoNum>;
impl TxBrpMtoNumR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxBrpMtoNum> {
        match self.bits {
            32 => Some(TxBrpMtoNum::Max),
            2 => Some(TxBrpMtoNum::Min),
            _ => None,
        }
    }
    #[doc = "Max number for TX BRP multi-to-one DMA trigger mapping sequence is 32"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == TxBrpMtoNum::Max
    }
    #[doc = "Min number for TX BRP multi-to-one DMA trigger mapping sequence is 2"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == TxBrpMtoNum::Min
    }
}
#[doc = "Field `TX_BRP_MTO_NUM` writer - Number of TX buffer request pending (BRP) signals for multi-to-one DMA trigger mapping sequence, starting from the buffer offset number selected by TX_BRP_MTO_OFFST bits"]
pub type TxBrpMtoNumW<'a, REG> = crate::FieldWriter<'a, REG, 6, TxBrpMtoNum>;
impl<'a, REG> TxBrpMtoNumW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Max number for TX BRP multi-to-one DMA trigger mapping sequence is 32"]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoNum::Max)
    }
    #[doc = "Min number for TX BRP multi-to-one DMA trigger mapping sequence is 2"]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(TxBrpMtoNum::Min)
    }
}
#[doc = "RX_FE_OTO_SEL is used to select the MCAN RX buffer filter event signal mapped to trigger fixed MCANSS DMA channel trigger\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RxFeOtoSel {
    #[doc = "1: Filter Event 1"]
    Fe1 = 1,
    #[doc = "0: Filter Event 0"]
    Fe0 = 0,
}
impl From<RxFeOtoSel> for bool {
    #[inline(always)]
    fn from(variant: RxFeOtoSel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RX_FE_OTO_SEL` reader - RX_FE_OTO_SEL is used to select the MCAN RX buffer filter event signal mapped to trigger fixed MCANSS DMA channel trigger"]
pub type RxFeOtoSelR = crate::BitReader<RxFeOtoSel>;
impl RxFeOtoSelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RxFeOtoSel {
        match self.bits {
            true => RxFeOtoSel::Fe1,
            false => RxFeOtoSel::Fe0,
        }
    }
    #[doc = "Filter Event 1"]
    #[inline(always)]
    pub fn is_fe_1(&self) -> bool {
        *self == RxFeOtoSel::Fe1
    }
    #[doc = "Filter Event 0"]
    #[inline(always)]
    pub fn is_fe_0(&self) -> bool {
        *self == RxFeOtoSel::Fe0
    }
}
#[doc = "Field `RX_FE_OTO_SEL` writer - RX_FE_OTO_SEL is used to select the MCAN RX buffer filter event signal mapped to trigger fixed MCANSS DMA channel trigger"]
pub type RxFeOtoSelW<'a, REG> = crate::BitWriter<'a, REG, RxFeOtoSel>;
impl<'a, REG> RxFeOtoSelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Filter Event 1"]
    #[inline(always)]
    pub fn fe_1(self) -> &'a mut crate::W<REG> {
        self.variant(RxFeOtoSel::Fe1)
    }
    #[doc = "Filter Event 0"]
    #[inline(always)]
    pub fn fe_0(self) -> &'a mut crate::W<REG> {
        self.variant(RxFeOtoSel::Fe0)
    }
}
#[doc = "Indicates the Rx-buffer (index x) to be mapped to FE_0 (FE001) and automatically maps and Rx buffer (index x+1) to FE_1 (FE010) Valid range: Rxbuffer (0) to Rxbuffer (30)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RxBufTtoOffst {
    #[doc = "30: Maximum index value: 30 Note: RX_FE_TTO_SEL Rx buffer index selection for FE01 cannot be 31, as Rxbuffer (index +1) maps to 32, which requires updating NDAT1 and NDAT2 value, which is not supported."]
    Max = 30,
    #[doc = "0: Minimum index value: 0"]
    Min = 0,
}
impl From<RxBufTtoOffst> for u8 {
    #[inline(always)]
    fn from(variant: RxBufTtoOffst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxBufTtoOffst {
    type Ux = u8;
}
impl crate::IsEnum for RxBufTtoOffst {}
#[doc = "Field `RX_BUF_TTO_OFFST` reader - Indicates the Rx-buffer (index x) to be mapped to FE_0 (FE001) and automatically maps and Rx buffer (index x+1) to FE_1 (FE010) Valid range: Rxbuffer (0) to Rxbuffer (30)"]
pub type RxBufTtoOffstR = crate::FieldReader<RxBufTtoOffst>;
impl RxBufTtoOffstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxBufTtoOffst> {
        match self.bits {
            30 => Some(RxBufTtoOffst::Max),
            0 => Some(RxBufTtoOffst::Min),
            _ => None,
        }
    }
    #[doc = "Maximum index value: 30 Note: RX_FE_TTO_SEL Rx buffer index selection for FE01 cannot be 31, as Rxbuffer (index +1) maps to 32, which requires updating NDAT1 and NDAT2 value, which is not supported."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == RxBufTtoOffst::Max
    }
    #[doc = "Minimum index value: 0"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == RxBufTtoOffst::Min
    }
}
#[doc = "Field `RX_BUF_TTO_OFFST` writer - Indicates the Rx-buffer (index x) to be mapped to FE_0 (FE001) and automatically maps and Rx buffer (index x+1) to FE_1 (FE010) Valid range: Rxbuffer (0) to Rxbuffer (30)"]
pub type RxBufTtoOffstW<'a, REG> = crate::FieldWriter<'a, REG, 5, RxBufTtoOffst>;
impl<'a, REG> RxBufTtoOffstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Maximum index value: 30 Note: RX_FE_TTO_SEL Rx buffer index selection for FE01 cannot be 31, as Rxbuffer (index +1) maps to 32, which requires updating NDAT1 and NDAT2 value, which is not supported."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(RxBufTtoOffst::Max)
    }
    #[doc = "Minimum index value: 0"]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(RxBufTtoOffst::Min)
    }
}
impl R {
    #[doc = "Bit 0 - DMA_TRIG_EN is used to enable/disable MCAN RX, TX triggers to MCANSS fixed DMA channel. $lt;Note to design$gt; check if this bit is needed depending on if similar functionality is enabled in the EXT_DMA aperture."]
    #[inline(always)]
    pub fn dma_trig_en(&self) -> DmaTrigEnR {
        DmaTrigEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:3 - DMA trigger select bits used to select between MCAN TX one-to-one mapping, MCAN TX multi-to-one round robin mapping and MCAN Rx one-to-one mapping options"]
    #[inline(always)]
    pub fn dma_trig_sel(&self) -> DmaTrigSelR {
        DmaTrigSelR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:8 - TX_BRP_OTO_SEL is used to select the MCAN TX buffer request pending (BRP) signal mapped to trigger fixed MCANSS DMA channel trigger"]
    #[inline(always)]
    pub fn tx_brp_oto_sel(&self) -> TxBrpOtoSelR {
        TxBrpOtoSelR::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - TX_BRP_MTO_OFFST selects the Tx buffer offset number for the multi-to-one round robin DMA trigger mode."]
    #[inline(always)]
    pub fn tx_brp_mto_offst(&self) -> TxBrpMtoOffstR {
        TxBrpMtoOffstR::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 16:21 - Number of TX buffer request pending (BRP) signals for multi-to-one DMA trigger mapping sequence, starting from the buffer offset number selected by TX_BRP_MTO_OFFST bits"]
    #[inline(always)]
    pub fn tx_brp_mto_num(&self) -> TxBrpMtoNumR {
        TxBrpMtoNumR::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 24 - RX_FE_OTO_SEL is used to select the MCAN RX buffer filter event signal mapped to trigger fixed MCANSS DMA channel trigger"]
    #[inline(always)]
    pub fn rx_fe_oto_sel(&self) -> RxFeOtoSelR {
        RxFeOtoSelR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 27:31 - Indicates the Rx-buffer (index x) to be mapped to FE_0 (FE001) and automatically maps and Rx buffer (index x+1) to FE_1 (FE010) Valid range: Rxbuffer (0) to Rxbuffer (30)"]
    #[inline(always)]
    pub fn rx_buf_tto_offst(&self) -> RxBufTtoOffstR {
        RxBufTtoOffstR::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - DMA_TRIG_EN is used to enable/disable MCAN RX, TX triggers to MCANSS fixed DMA channel. $lt;Note to design$gt; check if this bit is needed depending on if similar functionality is enabled in the EXT_DMA aperture."]
    #[inline(always)]
    #[must_use]
    pub fn dma_trig_en(&mut self) -> DmaTrigEnW<McanssDma0CtlSpec> {
        DmaTrigEnW::new(self, 0)
    }
    #[doc = "Bits 2:3 - DMA trigger select bits used to select between MCAN TX one-to-one mapping, MCAN TX multi-to-one round robin mapping and MCAN Rx one-to-one mapping options"]
    #[inline(always)]
    #[must_use]
    pub fn dma_trig_sel(&mut self) -> DmaTrigSelW<McanssDma0CtlSpec> {
        DmaTrigSelW::new(self, 2)
    }
    #[doc = "Bits 4:8 - TX_BRP_OTO_SEL is used to select the MCAN TX buffer request pending (BRP) signal mapped to trigger fixed MCANSS DMA channel trigger"]
    #[inline(always)]
    #[must_use]
    pub fn tx_brp_oto_sel(&mut self) -> TxBrpOtoSelW<McanssDma0CtlSpec> {
        TxBrpOtoSelW::new(self, 4)
    }
    #[doc = "Bits 10:14 - TX_BRP_MTO_OFFST selects the Tx buffer offset number for the multi-to-one round robin DMA trigger mode."]
    #[inline(always)]
    #[must_use]
    pub fn tx_brp_mto_offst(&mut self) -> TxBrpMtoOffstW<McanssDma0CtlSpec> {
        TxBrpMtoOffstW::new(self, 10)
    }
    #[doc = "Bits 16:21 - Number of TX buffer request pending (BRP) signals for multi-to-one DMA trigger mapping sequence, starting from the buffer offset number selected by TX_BRP_MTO_OFFST bits"]
    #[inline(always)]
    #[must_use]
    pub fn tx_brp_mto_num(&mut self) -> TxBrpMtoNumW<McanssDma0CtlSpec> {
        TxBrpMtoNumW::new(self, 16)
    }
    #[doc = "Bit 24 - RX_FE_OTO_SEL is used to select the MCAN RX buffer filter event signal mapped to trigger fixed MCANSS DMA channel trigger"]
    #[inline(always)]
    #[must_use]
    pub fn rx_fe_oto_sel(&mut self) -> RxFeOtoSelW<McanssDma0CtlSpec> {
        RxFeOtoSelW::new(self, 24)
    }
    #[doc = "Bits 27:31 - Indicates the Rx-buffer (index x) to be mapped to FE_0 (FE001) and automatically maps and Rx buffer (index x+1) to FE_1 (FE010) Valid range: Rxbuffer (0) to Rxbuffer (30)"]
    #[inline(always)]
    #[must_use]
    pub fn rx_buf_tto_offst(&mut self) -> RxBufTtoOffstW<McanssDma0CtlSpec> {
        RxBufTtoOffstW::new(self, 27)
    }
}
#[doc = "MCANSS fixed DMA0 control and configuration register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_dma0_ctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_dma0_ctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssDma0CtlSpec;
impl crate::RegisterSpec for McanssDma0CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_dma0_ctl::R`](R) reader structure"]
impl crate::Readable for McanssDma0CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanss_dma0_ctl::W`](W) writer structure"]
impl crate::Writable for McanssDma0CtlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANSS_DMA0_CTL to value 0x0002_0000"]
impl crate::Resettable for McanssDma0CtlSpec {
    const RESET_VALUE: u32 = 0x0002_0000;
}
