#[doc = "Register `ENABLE` reader"]
pub type R = crate::R<EnableSpec>;
#[doc = "Register `ENABLE` writer"]
pub type W = crate::W<EnableSpec>;
#[doc = "Enables the TOPsm (MCE)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsm {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Topsm> for bool {
    #[inline(always)]
    fn from(variant: Topsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSM` reader - Enables the TOPsm (MCE)"]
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
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Topsm::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Topsm::Dis
    }
}
#[doc = "Field `TOPSM` writer - Enables the TOPsm (MCE)"]
pub type TopsmW<'a, REG> = crate::BitWriter<'a, REG, Topsm>;
impl<'a, REG> TopsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::Dis)
    }
}
#[doc = "Enables the TX/RX FIFO\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txrxfifo {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Txrxfifo> for bool {
    #[inline(always)]
    fn from(variant: Txrxfifo) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXRXFIFO` reader - Enables the TX/RX FIFO"]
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
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txrxfifo::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txrxfifo::Dis
    }
}
#[doc = "Field `TXRXFIFO` writer - Enables the TX/RX FIFO"]
pub type TxrxfifoW<'a, REG> = crate::BitWriter<'a, REG, Txrxfifo>;
impl<'a, REG> TxrxfifoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txrxfifo::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txrxfifo::Dis)
    }
}
#[doc = "Enables the Modem Timebase\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timebase {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Timebase> for bool {
    #[inline(always)]
    fn from(variant: Timebase) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMEBASE` reader - Enables the Modem Timebase"]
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
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timebase::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timebase::Dis
    }
}
#[doc = "Field `TIMEBASE` writer - Enables the Modem Timebase"]
pub type TimebaseW<'a, REG> = crate::BitWriter<'a, REG, Timebase>;
impl<'a, REG> TimebaseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Timebase::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Timebase::Dis)
    }
}
#[doc = "Enables the Modulator\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modulator {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Modulator> for bool {
    #[inline(always)]
    fn from(variant: Modulator) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODULATOR` reader - Enables the Modulator"]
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
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Modulator::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Modulator::Dis
    }
}
#[doc = "Field `MODULATOR` writer - Enables the Modulator"]
pub type ModulatorW<'a, REG> = crate::BitWriter<'a, REG, Modulator>;
impl<'a, REG> ModulatorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Modulator::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Modulator::Dis)
    }
}
#[doc = "Enables the Demodulator\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demodulator {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Demodulator> for bool {
    #[inline(always)]
    fn from(variant: Demodulator) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMODULATOR` reader - Enables the Demodulator"]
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
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Demodulator::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Demodulator::Dis
    }
}
#[doc = "Field `DEMODULATOR` writer - Enables the Demodulator"]
pub type DemodulatorW<'a, REG> = crate::BitWriter<'a, REG, Demodulator>;
impl<'a, REG> DemodulatorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Demodulator::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Demodulator::Dis)
    }
}
#[doc = "Enables the ADC Digital interface\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdig {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Adcdig> for bool {
    #[inline(always)]
    fn from(variant: Adcdig) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCDIG` reader - Enables the ADC Digital interface"]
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
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adcdig::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adcdig::Dis
    }
}
#[doc = "Field `ADCDIG` writer - Enables the ADC Digital interface"]
pub type AdcdigW<'a, REG> = crate::BitWriter<'a, REG, Adcdig>;
impl<'a, REG> AdcdigW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdig::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdig::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Enables the TOPsm (MCE)"]
    #[inline(always)]
    pub fn topsm(&self) -> TopsmR {
        TopsmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enables the TX/RX FIFO"]
    #[inline(always)]
    pub fn txrxfifo(&self) -> TxrxfifoR {
        TxrxfifoR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enables the Modem Timebase"]
    #[inline(always)]
    pub fn timebase(&self) -> TimebaseR {
        TimebaseR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Enables the Modulator"]
    #[inline(always)]
    pub fn modulator(&self) -> ModulatorR {
        ModulatorR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Enables the Demodulator"]
    #[inline(always)]
    pub fn demodulator(&self) -> DemodulatorR {
        DemodulatorR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Enables the ADC Digital interface"]
    #[inline(always)]
    pub fn adcdig(&self) -> AdcdigR {
        AdcdigR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enables the TOPsm (MCE)"]
    #[inline(always)]
    #[must_use]
    pub fn topsm(&mut self) -> TopsmW<EnableSpec> {
        TopsmW::new(self, 0)
    }
    #[doc = "Bit 1 - Enables the TX/RX FIFO"]
    #[inline(always)]
    #[must_use]
    pub fn txrxfifo(&mut self) -> TxrxfifoW<EnableSpec> {
        TxrxfifoW::new(self, 1)
    }
    #[doc = "Bit 2 - Enables the Modem Timebase"]
    #[inline(always)]
    #[must_use]
    pub fn timebase(&mut self) -> TimebaseW<EnableSpec> {
        TimebaseW::new(self, 2)
    }
    #[doc = "Bit 3 - Enables the Modulator"]
    #[inline(always)]
    #[must_use]
    pub fn modulator(&mut self) -> ModulatorW<EnableSpec> {
        ModulatorW::new(self, 3)
    }
    #[doc = "Bit 4 - Enables the Demodulator"]
    #[inline(always)]
    #[must_use]
    pub fn demodulator(&mut self) -> DemodulatorW<EnableSpec> {
        DemodulatorW::new(self, 4)
    }
    #[doc = "Bit 5 - Enables the ADC Digital interface"]
    #[inline(always)]
    #[must_use]
    pub fn adcdig(&mut self) -> AdcdigW<EnableSpec> {
        AdcdigW::new(self, 5)
    }
}
#[doc = "Modem Enable Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`enable::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`enable::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EnableSpec;
impl crate::RegisterSpec for EnableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`enable::R`](R) reader structure"]
impl crate::Readable for EnableSpec {}
#[doc = "`write(|w| ..)` method takes [`enable::W`](W) writer structure"]
impl crate::Writable for EnableSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ENABLE to value 0"]
impl crate::Resettable for EnableSpec {
    const RESET_VALUE: u32 = 0;
}
