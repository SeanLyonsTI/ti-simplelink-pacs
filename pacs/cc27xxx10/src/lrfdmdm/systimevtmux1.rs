#[doc = "Register `SYSTIMEVTMUX1` reader"]
pub type R = crate::R<Systimevtmux1Spec>;
#[doc = "Register `SYSTIMEVTMUX1` writer"]
pub type W = crate::W<Systimevtmux1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel2 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sel2> for u8 {
    #[inline(always)]
    fn from(variant: Sel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel2 {
    type Ux = u8;
}
impl crate::IsEnum for Sel2 {}
#[doc = "Field `SEL2` reader - Internal. Only to be used through TI provided API."]
pub type Sel2R = crate::FieldReader<Sel2>;
impl Sel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel2> {
        match self.bits {
            63 => Some(Sel2::Allones),
            0 => Some(Sel2::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sel2::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sel2::Allzeros
    }
}
#[doc = "Field `SEL2` writer - Internal. Only to be used through TI provided API."]
pub type Sel2W<'a, REG> = crate::FieldWriter<'a, REG, 6, Sel2>;
impl<'a, REG> Sel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sel2::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sel2::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel2(&self) -> Sel2R {
        Sel2R::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel2(&mut self) -> Sel2W<Systimevtmux1Spec> {
        Sel2W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimevtmux1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`systimevtmux1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Systimevtmux1Spec;
impl crate::RegisterSpec for Systimevtmux1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimevtmux1::R`](R) reader structure"]
impl crate::Readable for Systimevtmux1Spec {}
#[doc = "`write(|w| ..)` method takes [`systimevtmux1::W`](W) writer structure"]
impl crate::Writable for Systimevtmux1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYSTIMEVTMUX1 to value 0"]
impl crate::Resettable for Systimevtmux1Spec {
    const RESET_VALUE: u32 = 0;
}
