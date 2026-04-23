#[doc = "Register `FWSRC_ENABLE` reader"]
pub type R = crate::R<FwsrcEnableSpec>;
#[doc = "Register `FWSRC_ENABLE` writer"]
pub type W = crate::W<FwsrcEnableSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Topsm> for bool {
    #[inline(always)]
    fn from(variant: Topsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSM` reader - Internal. Only to be used through TI provided API."]
pub type TopsmR = crate::BitReader<Topsm>;
impl TopsmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Topsm {
        match self.bits {
            true => Topsm::En,
            false => Topsm::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Topsm::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Topsm::Dis
    }
}
#[doc = "Field `TOPSM` writer - Internal. Only to be used through TI provided API."]
pub type TopsmW<'a, REG> = crate::BitWriter<'a, REG, Topsm>;
impl<'a, REG> TopsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txrxfifo {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txrxfifo> for bool {
    #[inline(always)]
    fn from(variant: Txrxfifo) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXRXFIFO` reader - Internal. Only to be used through TI provided API."]
pub type TxrxfifoR = crate::BitReader<Txrxfifo>;
impl TxrxfifoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txrxfifo {
        match self.bits {
            true => Txrxfifo::En,
            false => Txrxfifo::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txrxfifo::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txrxfifo::Dis
    }
}
#[doc = "Field `TXRXFIFO` writer - Internal. Only to be used through TI provided API."]
pub type TxrxfifoW<'a, REG> = crate::BitWriter<'a, REG, Txrxfifo>;
impl<'a, REG> TxrxfifoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txrxfifo::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txrxfifo::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timebase {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Timebase> for bool {
    #[inline(always)]
    fn from(variant: Timebase) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMEBASE` reader - Internal. Only to be used through TI provided API."]
pub type TimebaseR = crate::BitReader<Timebase>;
impl TimebaseR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timebase {
        match self.bits {
            true => Timebase::En,
            false => Timebase::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timebase::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timebase::Dis
    }
}
#[doc = "Field `TIMEBASE` writer - Internal. Only to be used through TI provided API."]
pub type TimebaseW<'a, REG> = crate::BitWriter<'a, REG, Timebase>;
impl<'a, REG> TimebaseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Timebase::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Timebase::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modulator {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Modulator> for bool {
    #[inline(always)]
    fn from(variant: Modulator) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODULATOR` reader - Internal. Only to be used through TI provided API."]
pub type ModulatorR = crate::BitReader<Modulator>;
impl ModulatorR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Modulator {
        match self.bits {
            true => Modulator::En,
            false => Modulator::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Modulator::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Modulator::Dis
    }
}
#[doc = "Field `MODULATOR` writer - Internal. Only to be used through TI provided API."]
pub type ModulatorW<'a, REG> = crate::BitWriter<'a, REG, Modulator>;
impl<'a, REG> ModulatorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Modulator::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Modulator::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demodulator {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Demodulator> for bool {
    #[inline(always)]
    fn from(variant: Demodulator) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMODULATOR` reader - Internal. Only to be used through TI provided API."]
pub type DemodulatorR = crate::BitReader<Demodulator>;
impl DemodulatorR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demodulator {
        match self.bits {
            true => Demodulator::En,
            false => Demodulator::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Demodulator::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Demodulator::Dis
    }
}
#[doc = "Field `DEMODULATOR` writer - Internal. Only to be used through TI provided API."]
pub type DemodulatorW<'a, REG> = crate::BitWriter<'a, REG, Demodulator>;
impl<'a, REG> DemodulatorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Demodulator::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Demodulator::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdig {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Adcdig> for bool {
    #[inline(always)]
    fn from(variant: Adcdig) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCDIG` reader - Internal. Only to be used through TI provided API."]
pub type AdcdigR = crate::BitReader<Adcdig>;
impl AdcdigR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcdig {
        match self.bits {
            true => Adcdig::En,
            false => Adcdig::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adcdig::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adcdig::Dis
    }
}
#[doc = "Field `ADCDIG` writer - Internal. Only to be used through TI provided API."]
pub type AdcdigW<'a, REG> = crate::BitWriter<'a, REG, Adcdig>;
impl<'a, REG> AdcdigW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdig::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdig::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Bank> for bool {
    #[inline(always)]
    fn from(variant: Bank) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BANK` reader - Internal. Only to be used through TI provided API."]
pub type BankR = crate::BitReader<Bank>;
impl BankR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bank {
        match self.bits {
            true => Bank::One,
            false => Bank::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Bank::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Bank::Zero
    }
}
#[doc = "Field `BANK` writer - Internal. Only to be used through TI provided API."]
pub type BankW<'a, REG> = crate::BitWriter<'a, REG, Bank>;
impl<'a, REG> BankW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Bank::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Bank::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fwram {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    S2rram = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mdmram = 0,
}
impl From<Fwram> for bool {
    #[inline(always)]
    fn from(variant: Fwram) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FWRAM` reader - Internal. Only to be used through TI provided API."]
pub type FwramR = crate::BitReader<Fwram>;
impl FwramR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fwram {
        match self.bits {
            true => Fwram::S2rram,
            false => Fwram::Mdmram,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_s2rram(&self) -> bool {
        *self == Fwram::S2rram
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mdmram(&self) -> bool {
        *self == Fwram::Mdmram
    }
}
#[doc = "Field `FWRAM` writer - Internal. Only to be used through TI provided API."]
pub type FwramW<'a, REG> = crate::BitWriter<'a, REG, Fwram>;
impl<'a, REG> FwramW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rram(self) -> &'a mut crate::W<REG> {
        self.variant(Fwram::S2rram)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmram(self) -> &'a mut crate::W<REG> {
        self.variant(Fwram::Mdmram)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dataram {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    S2rram = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mdmram = 0,
}
impl From<Dataram> for bool {
    #[inline(always)]
    fn from(variant: Dataram) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATARAM` reader - Internal. Only to be used through TI provided API."]
pub type DataramR = crate::BitReader<Dataram>;
impl DataramR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dataram {
        match self.bits {
            true => Dataram::S2rram,
            false => Dataram::Mdmram,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_s2rram(&self) -> bool {
        *self == Dataram::S2rram
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mdmram(&self) -> bool {
        *self == Dataram::Mdmram
    }
}
#[doc = "Field `DATARAM` writer - Internal. Only to be used through TI provided API."]
pub type DataramW<'a, REG> = crate::BitWriter<'a, REG, Dataram>;
impl<'a, REG> DataramW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rram(self) -> &'a mut crate::W<REG> {
        self.variant(Dataram::S2rram)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmram(self) -> &'a mut crate::W<REG> {
        self.variant(Dataram::Mdmram)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsm(&self) -> TopsmR {
        TopsmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txrxfifo(&self) -> TxrxfifoR {
        TxrxfifoR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timebase(&self) -> TimebaseR {
        TimebaseR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn modulator(&self) -> ModulatorR {
        ModulatorR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demodulator(&self) -> DemodulatorR {
        DemodulatorR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdig(&self) -> AdcdigR {
        AdcdigR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bank(&self) -> BankR {
        BankR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fwram(&self) -> FwramR {
        FwramR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dataram(&self) -> DataramR {
        DataramR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsm(&mut self) -> TopsmW<FwsrcEnableSpec> {
        TopsmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txrxfifo(&mut self) -> TxrxfifoW<FwsrcEnableSpec> {
        TxrxfifoW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timebase(&mut self) -> TimebaseW<FwsrcEnableSpec> {
        TimebaseW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn modulator(&mut self) -> ModulatorW<FwsrcEnableSpec> {
        ModulatorW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demodulator(&mut self) -> DemodulatorW<FwsrcEnableSpec> {
        DemodulatorW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdig(&mut self) -> AdcdigW<FwsrcEnableSpec> {
        AdcdigW::new(self, 5)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bank(&mut self) -> BankW<FwsrcEnableSpec> {
        BankW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fwram(&mut self) -> FwramW<FwsrcEnableSpec> {
        FwramW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dataram(&mut self) -> DataramW<FwsrcEnableSpec> {
        DataramW::new(self, 18)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc_enable::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc_enable::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FwsrcEnableSpec;
impl crate::RegisterSpec for FwsrcEnableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fwsrc_enable::R`](R) reader structure"]
impl crate::Readable for FwsrcEnableSpec {}
#[doc = "`write(|w| ..)` method takes [`fwsrc_enable::W`](W) writer structure"]
impl crate::Writable for FwsrcEnableSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FWSRC_ENABLE to value 0"]
impl crate::Resettable for FwsrcEnableSpec {
    const RESET_VALUE: u32 = 0;
}
