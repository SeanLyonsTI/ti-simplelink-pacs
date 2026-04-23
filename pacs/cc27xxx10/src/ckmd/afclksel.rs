#[doc = "Register `AFCLKSEL` reader"]
pub type R = crate::R<AfclkselSpec>;
#[doc = "Register `AFCLKSEL` writer"]
pub type W = crate::W<AfclkselSpec>;
#[doc = "Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Src {
    #[doc = "4: External clock"]
    Clkext = 4,
    #[doc = "3: 48MHz reference clock (HFXT)"]
    Clkref = 3,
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
            4 => Some(Src::Clkext),
            3 => Some(Src::Clkref),
            2 => Some(Src::Clkhf),
            1 => Some(Src::Clkaf),
            0 => Some(Src::Dis),
            _ => None,
        }
    }
    #[doc = "External clock"]
    #[inline(always)]
    pub fn is_clkext(&self) -> bool {
        *self == Src::Clkext
    }
    #[doc = "48MHz reference clock (HFXT)"]
    #[inline(always)]
    pub fn is_clkref(&self) -> bool {
        *self == Src::Clkref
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
pub type SrcW<'a, REG> = crate::FieldWriter<'a, REG, 3, Src>;
impl<'a, REG> SrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "External clock"]
    #[inline(always)]
    pub fn clkext(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Clkext)
    }
    #[doc = "48MHz reference clock (HFXT)"]
    #[inline(always)]
    pub fn clkref(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Clkref)
    }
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
    #[doc = "Bits 0:2 - Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP."]
    #[inline(always)]
    pub fn src(&self) -> SrcR {
        SrcR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Select audio frequency clock source Software should make sure that proper clock is selected before enabling the audio IP."]
    #[inline(always)]
    #[must_use]
    pub fn src(&mut self) -> SrcW<AfclkselSpec> {
        SrcW::new(self, 0)
    }
}
#[doc = "Audio clock selection\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`afclksel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`afclksel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AfclkselSpec;
impl crate::RegisterSpec for AfclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`afclksel::R`](R) reader structure"]
impl crate::Readable for AfclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`afclksel::W`](W) writer structure"]
impl crate::Writable for AfclkselSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AFCLKSEL to value 0"]
impl crate::Resettable for AfclkselSpec {
    const RESET_VALUE: u32 = 0;
}
