#[doc = "Register `INIT` reader"]
pub type R = crate::R<InitSpec>;
#[doc = "Register `INIT` writer"]
pub type W = crate::W<InitSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Topsm> for bool {
    #[inline(always)]
    fn from(variant: Topsm) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txrxfifo {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Txrxfifo> for bool {
    #[inline(always)]
    fn from(variant: Txrxfifo) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Txrxfifo::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Txrxfifo::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timebase {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Timebase> for bool {
    #[inline(always)]
    fn from(variant: Timebase) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Timebase::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Timebase::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modulator {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Modulator> for bool {
    #[inline(always)]
    fn from(variant: Modulator) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Modulator::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Modulator::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demodulator {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Demodulator> for bool {
    #[inline(always)]
    fn from(variant: Demodulator) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Demodulator::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Demodulator::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdig {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Adcdig> for bool {
    #[inline(always)]
    fn from(variant: Adcdig) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdig::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdig::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsm(&mut self) -> TopsmW<InitSpec> {
        TopsmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txrxfifo(&mut self) -> TxrxfifoW<InitSpec> {
        TxrxfifoW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timebase(&mut self) -> TimebaseW<InitSpec> {
        TimebaseW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn modulator(&mut self) -> ModulatorW<InitSpec> {
        ModulatorW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demodulator(&mut self) -> DemodulatorW<InitSpec> {
        DemodulatorW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdig(&mut self) -> AdcdigW<InitSpec> {
        AdcdigW::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`init::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`init::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InitSpec;
impl crate::RegisterSpec for InitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`init::R`](R) reader structure"]
impl crate::Readable for InitSpec {}
#[doc = "`write(|w| ..)` method takes [`init::W`](W) writer structure"]
impl crate::Writable for InitSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets INIT to value 0"]
impl crate::Resettable for InitSpec {
    const RESET_VALUE: u32 = 0;
}
