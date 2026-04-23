#[doc = "Register `HFXTCTL` reader"]
pub type R = crate::R<HfxtctlSpec>;
#[doc = "Register `HFXTCTL` writer"]
pub type W = crate::W<HfxtctlSpec>;
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HPBUFEN` reader - High performance clock buffer enable. This bit controls the clock output for the RF PLL. It is required for radio operation."]
pub type HpbufenR = crate::BitReader;
#[doc = "Field `HPBUFEN` writer - High performance clock buffer enable. This bit controls the clock output for the RF PLL. It is required for radio operation."]
pub type HpbufenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AUTOEN` reader - Internal. Only to be used through TI provided API."]
pub type AutoenR = crate::BitReader;
#[doc = "Field `AUTOEN` writer - Internal. Only to be used through TI provided API."]
pub type AutoenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Type of temperature compensated crystal used. Only has effect if TCXOMODE is set.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tcxotype {
    #[doc = "1: Use with CMOS TCXO"]
    Cmos = 1,
    #[doc = "0: Use with clipped-sine TCXO"]
    Clippedsine = 0,
}
impl From<Tcxotype> for bool {
    #[inline(always)]
    fn from(variant: Tcxotype) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TCXOTYPE` reader - Type of temperature compensated crystal used. Only has effect if TCXOMODE is set."]
pub type TcxotypeR = crate::BitReader<Tcxotype>;
impl TcxotypeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tcxotype {
        match self.bits {
            true => Tcxotype::Cmos,
            false => Tcxotype::Clippedsine,
        }
    }
    #[doc = "Use with CMOS TCXO"]
    #[inline(always)]
    pub fn is_cmos(&self) -> bool {
        *self == Tcxotype::Cmos
    }
    #[doc = "Use with clipped-sine TCXO"]
    #[inline(always)]
    pub fn is_clippedsine(&self) -> bool {
        *self == Tcxotype::Clippedsine
    }
}
#[doc = "Field `TCXOTYPE` writer - Type of temperature compensated crystal used. Only has effect if TCXOMODE is set."]
pub type TcxotypeW<'a, REG> = crate::BitWriter<'a, REG, Tcxotype>;
impl<'a, REG> TcxotypeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Use with CMOS TCXO"]
    #[inline(always)]
    pub fn cmos(self) -> &'a mut crate::W<REG> {
        self.variant(Tcxotype::Cmos)
    }
    #[doc = "Use with clipped-sine TCXO"]
    #[inline(always)]
    pub fn clippedsine(self) -> &'a mut crate::W<REG> {
        self.variant(Tcxotype::Clippedsine)
    }
}
#[doc = "Field `TCXOMODE` reader - Temperature compensated crystal oscillator mode. Set this bit if a TXCO is connected."]
pub type TcxomodeR = crate::BitReader;
#[doc = "Field `TCXOMODE` writer - Temperature compensated crystal oscillator mode. Set this bit if a TXCO is connected."]
pub type TcxomodeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `QUALDLY` reader - Skip potentially unstable clock cycles after enabling HFXT. Number of cycles skipped is 8*QUALDLY."]
pub type QualdlyR = crate::FieldReader<u16>;
#[doc = "Field `QUALDLY` writer - Skip potentially unstable clock cycles after enabling HFXT. Number of cycles skipped is 8*QUALDLY."]
pub type QualdlyW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `QUALBYP` reader - Internal. Only to be used through TI provided API."]
pub type QualbypR = crate::BitReader;
#[doc = "Field `QUALBYP` writer - Internal. Only to be used through TI provided API."]
pub type QualbypW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INJECT` reader - Internal. Only to be used through TI provided API."]
pub type InjectR = crate::BitReader;
#[doc = "Field `INJECT` writer - Internal. Only to be used through TI provided API."]
pub type InjectW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LPBUFEN` reader - Internal. Only to be used through TI provided API."]
pub type LpbufenR = crate::BitReader;
#[doc = "Field `LPBUFEN` writer - Internal. Only to be used through TI provided API."]
pub type LpbufenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIASEN` reader - Internal. Only to be used through TI provided API."]
pub type BiasenR = crate::BitReader;
#[doc = "Field `BIASEN` writer - Internal. Only to be used through TI provided API."]
pub type BiasenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AMPOVR` reader - Internal. Only to be used through TI provided API."]
pub type AmpovrR = crate::BitReader;
#[doc = "Field `AMPOVR` writer - Internal. Only to be used through TI provided API."]
pub type AmpovrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - High performance clock buffer enable. This bit controls the clock output for the RF PLL. It is required for radio operation."]
    #[inline(always)]
    pub fn hpbufen(&self) -> HpbufenR {
        HpbufenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn autoen(&self) -> AutoenR {
        AutoenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 6 - Type of temperature compensated crystal used. Only has effect if TCXOMODE is set."]
    #[inline(always)]
    pub fn tcxotype(&self) -> TcxotypeR {
        TcxotypeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Temperature compensated crystal oscillator mode. Set this bit if a TXCO is connected."]
    #[inline(always)]
    pub fn tcxomode(&self) -> TcxomodeR {
        TcxomodeR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:19 - Skip potentially unstable clock cycles after enabling HFXT. Number of cycles skipped is 8*QUALDLY."]
    #[inline(always)]
    pub fn qualdly(&self) -> QualdlyR {
        QualdlyR::new(((self.bits >> 8) & 0x0fff) as u16)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qualbyp(&self) -> QualbypR {
        QualbypR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn inject(&self) -> InjectR {
        InjectR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lpbufen(&self) -> LpbufenR {
        LpbufenR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn biasen(&self) -> BiasenR {
        BiasenR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ampovr(&self) -> AmpovrR {
        AmpovrR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<HfxtctlSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - High performance clock buffer enable. This bit controls the clock output for the RF PLL. It is required for radio operation."]
    #[inline(always)]
    #[must_use]
    pub fn hpbufen(&mut self) -> HpbufenW<HfxtctlSpec> {
        HpbufenW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn autoen(&mut self) -> AutoenW<HfxtctlSpec> {
        AutoenW::new(self, 2)
    }
    #[doc = "Bit 6 - Type of temperature compensated crystal used. Only has effect if TCXOMODE is set."]
    #[inline(always)]
    #[must_use]
    pub fn tcxotype(&mut self) -> TcxotypeW<HfxtctlSpec> {
        TcxotypeW::new(self, 6)
    }
    #[doc = "Bit 7 - Temperature compensated crystal oscillator mode. Set this bit if a TXCO is connected."]
    #[inline(always)]
    #[must_use]
    pub fn tcxomode(&mut self) -> TcxomodeW<HfxtctlSpec> {
        TcxomodeW::new(self, 7)
    }
    #[doc = "Bits 8:19 - Skip potentially unstable clock cycles after enabling HFXT. Number of cycles skipped is 8*QUALDLY."]
    #[inline(always)]
    #[must_use]
    pub fn qualdly(&mut self) -> QualdlyW<HfxtctlSpec> {
        QualdlyW::new(self, 8)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qualbyp(&mut self) -> QualbypW<HfxtctlSpec> {
        QualbypW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn inject(&mut self) -> InjectW<HfxtctlSpec> {
        InjectW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lpbufen(&mut self) -> LpbufenW<HfxtctlSpec> {
        LpbufenW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn biasen(&mut self) -> BiasenW<HfxtctlSpec> {
        BiasenW::new(self, 26)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ampovr(&mut self) -> AmpovrW<HfxtctlSpec> {
        AmpovrW::new(self, 31)
    }
}
#[doc = "High frequency crystal control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxtctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfxtctlSpec;
impl crate::RegisterSpec for HfxtctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfxtctl::R`](R) reader structure"]
impl crate::Readable for HfxtctlSpec {}
#[doc = "`write(|w| ..)` method takes [`hfxtctl::W`](W) writer structure"]
impl crate::Writable for HfxtctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets HFXTCTL to value 0"]
impl crate::Resettable for HfxtctlSpec {
    const RESET_VALUE: u32 = 0;
}
