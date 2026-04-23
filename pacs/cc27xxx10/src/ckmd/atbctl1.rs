#[doc = "Register `ATBCTL1` reader"]
pub type R = crate::R<Atbctl1Spec>;
#[doc = "Register `ATBCTL1` writer"]
pub type W = crate::W<Atbctl1Spec>;
#[doc = "Field `HFOSC` reader - Internal. Only to be used through TI provided API."]
pub type HfoscR = crate::FieldReader;
#[doc = "Field `HFOSC` writer - Internal. Only to be used through TI provided API."]
pub type HfoscW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `HFXT` reader - Internal. Only to be used through TI provided API."]
pub type HfxtR = crate::BitReader;
#[doc = "Field `HFXT` writer - Internal. Only to be used through TI provided API."]
pub type HfxtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lfmon {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Test2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Test1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Lfmon> for u8 {
    #[inline(always)]
    fn from(variant: Lfmon) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lfmon {
    type Ux = u8;
}
impl crate::IsEnum for Lfmon {}
#[doc = "Field `LFMON` reader - Internal. Only to be used through TI provided API."]
pub type LfmonR = crate::FieldReader<Lfmon>;
impl LfmonR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Lfmon> {
        match self.bits {
            2 => Some(Lfmon::Test2),
            1 => Some(Lfmon::Test1),
            0 => Some(Lfmon::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_test2(&self) -> bool {
        *self == Lfmon::Test2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_test1(&self) -> bool {
        *self == Lfmon::Test1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Lfmon::Off
    }
}
#[doc = "Field `LFMON` writer - Internal. Only to be used through TI provided API."]
pub type LfmonW<'a, REG> = crate::FieldWriter<'a, REG, 2, Lfmon>;
impl<'a, REG> LfmonW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn test2(self) -> &'a mut crate::W<REG> {
        self.variant(Lfmon::Test2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn test1(self) -> &'a mut crate::W<REG> {
        self.variant(Lfmon::Test1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Lfmon::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lfxt {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Testclk = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Lfxt> for bool {
    #[inline(always)]
    fn from(variant: Lfxt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LFXT` reader - Internal. Only to be used through TI provided API."]
pub type LfxtR = crate::BitReader<Lfxt>;
impl LfxtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lfxt {
        match self.bits {
            true => Lfxt::Testclk,
            false => Lfxt::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_testclk(&self) -> bool {
        *self == Lfxt::Testclk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Lfxt::Off
    }
}
#[doc = "Field `LFXT` writer - Internal. Only to be used through TI provided API."]
pub type LfxtW<'a, REG> = crate::BitWriter<'a, REG, Lfxt>;
impl<'a, REG> LfxtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn testclk(self) -> &'a mut crate::W<REG> {
        self.variant(Lfxt::Testclk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Lfxt::Off)
    }
}
#[doc = "Field `NABIAS` reader - Internal. Only to be used through TI provided API."]
pub type NabiasR = crate::BitReader;
#[doc = "Field `NABIAS` writer - Internal. Only to be used through TI provided API."]
pub type NabiasW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lfosc {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Both = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Vddlocal = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Testclk = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Lfosc> for u8 {
    #[inline(always)]
    fn from(variant: Lfosc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lfosc {
    type Ux = u8;
}
impl crate::IsEnum for Lfosc {}
#[doc = "Field `LFOSC` reader - Internal. Only to be used through TI provided API."]
pub type LfoscR = crate::FieldReader<Lfosc>;
impl LfoscR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lfosc {
        match self.bits {
            3 => Lfosc::Both,
            2 => Lfosc::Vddlocal,
            1 => Lfosc::Testclk,
            0 => Lfosc::Off,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_both(&self) -> bool {
        *self == Lfosc::Both
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vddlocal(&self) -> bool {
        *self == Lfosc::Vddlocal
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_testclk(&self) -> bool {
        *self == Lfosc::Testclk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Lfosc::Off
    }
}
#[doc = "Field `LFOSC` writer - Internal. Only to be used through TI provided API."]
pub type LfoscW<'a, REG> = crate::FieldWriter<'a, REG, 2, Lfosc, crate::Safe>;
impl<'a, REG> LfoscW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn both(self) -> &'a mut crate::W<REG> {
        self.variant(Lfosc::Both)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vddlocal(self) -> &'a mut crate::W<REG> {
        self.variant(Lfosc::Vddlocal)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn testclk(self) -> &'a mut crate::W<REG> {
        self.variant(Lfosc::Testclk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Lfosc::Off)
    }
}
#[doc = "Field `AFOSC` reader - Internal. Only to be used through TI provided API."]
pub type AfoscR = crate::FieldReader;
#[doc = "Field `AFOSC` writer - Internal. Only to be used through TI provided API."]
pub type AfoscW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `BGAP` reader - Internal. Only to be used through TI provided API."]
pub type BgapR = crate::BitReader;
#[doc = "Field `BGAP` writer - Internal. Only to be used through TI provided API."]
pub type BgapW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc(&self) -> HfoscR {
        HfoscR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxt(&self) -> HfxtR {
        HfxtR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfmon(&self) -> LfmonR {
        LfmonR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfxt(&self) -> LfxtR {
        LfxtR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nabias(&self) -> NabiasR {
        NabiasR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfosc(&self) -> LfoscR {
        LfoscR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bits 15:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afosc(&self) -> AfoscR {
        AfoscR::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bgap(&self) -> BgapR {
        BgapR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfosc(&mut self) -> HfoscW<Atbctl1Spec> {
        HfoscW::new(self, 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfxt(&mut self) -> HfxtW<Atbctl1Spec> {
        HfxtW::new(self, 7)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfmon(&mut self) -> LfmonW<Atbctl1Spec> {
        LfmonW::new(self, 8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfxt(&mut self) -> LfxtW<Atbctl1Spec> {
        LfxtW::new(self, 10)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn nabias(&mut self) -> NabiasW<Atbctl1Spec> {
        NabiasW::new(self, 12)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfosc(&mut self) -> LfoscW<Atbctl1Spec> {
        LfoscW::new(self, 13)
    }
    #[doc = "Bits 15:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afosc(&mut self) -> AfoscW<Atbctl1Spec> {
        AfoscW::new(self, 15)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bgap(&mut self) -> BgapW<Atbctl1Spec> {
        BgapW::new(self, 18)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atbctl1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atbctl1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Atbctl1Spec;
impl crate::RegisterSpec for Atbctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`atbctl1::R`](R) reader structure"]
impl crate::Readable for Atbctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`atbctl1::W`](W) writer structure"]
impl crate::Writable for Atbctl1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ATBCTL1 to value 0"]
impl crate::Resettable for Atbctl1Spec {
    const RESET_VALUE: u32 = 0;
}
