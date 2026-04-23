#[doc = "Register `CANCLKSEL` reader"]
pub type R = crate::R<CanclkselSpec>;
#[doc = "Register `CANCLKSEL` writer"]
pub type W = crate::W<CanclkselSpec>;
#[doc = "Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Src {
    #[doc = "2: 96MHz CLKHF"]
    Clkhf = 2,
    #[doc = "1: AFOSC clock"]
    Clkaf = 1,
    #[doc = "0: Clock disabled"]
    Dis = 0,
}
impl From<Src> for u8 {
    #[inline(always)]
    fn from(variant: Src) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Src {
    type Ux = u8;
}
impl crate::IsEnum for Src {}
#[doc = "Field `SRC` reader - Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP."]
pub type SrcR = crate::FieldReader<Src>;
impl SrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Src> {
        match self.bits {
            2 => Some(Src::Clkhf),
            1 => Some(Src::Clkaf),
            0 => Some(Src::Dis),
            _ => None,
        }
    }
    #[doc = "96MHz CLKHF"]
    #[inline(always)]
    pub fn is_clkhf(&self) -> bool {
        *self == Src::Clkhf
    }
    #[doc = "AFOSC clock"]
    #[inline(always)]
    pub fn is_clkaf(&self) -> bool {
        *self == Src::Clkaf
    }
    #[doc = "Clock disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Src::Dis
    }
}
#[doc = "Field `SRC` writer - Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP."]
pub type SrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Src>;
impl<'a, REG> SrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "96MHz CLKHF"]
    #[inline(always)]
    pub fn clkhf(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Clkhf)
    }
    #[doc = "AFOSC clock"]
    #[inline(always)]
    pub fn clkaf(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Clkaf)
    }
    #[doc = "Clock disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dis)
    }
}
impl R {
    #[doc = "Bits 0:1 - Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP."]
    #[inline(always)]
    pub fn src(&self) -> SrcR {
        SrcR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP."]
    #[inline(always)]
    #[must_use]
    pub fn src(&mut self) -> SrcW<CanclkselSpec> {
        SrcW::new(self, 0)
    }
}
#[doc = "CAN clock selection\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`canclksel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`canclksel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CanclkselSpec;
impl crate::RegisterSpec for CanclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`canclksel::R`](R) reader structure"]
impl crate::Readable for CanclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`canclksel::W`](W) writer structure"]
impl crate::Writable for CanclkselSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CANCLKSEL to value 0"]
impl crate::Resettable for CanclkselSpec {
    const RESET_VALUE: u32 = 0;
}
