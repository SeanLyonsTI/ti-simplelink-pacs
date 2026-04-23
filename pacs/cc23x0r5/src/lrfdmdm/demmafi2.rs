#[doc = "Register `DEMMAFI2` reader"]
pub type R = crate::R<Demmafi2Spec>;
#[doc = "Register `DEMMAFI2` writer"]
pub type W = crate::W<Demmafi2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum C4 {
    #[doc = "511: Internal. Only to be used through TI provided API."]
    Allones = 511,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C4> for u16 {
    #[inline(always)]
    fn from(variant: C4) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C4 {
    type Ux = u16;
}
impl crate::IsEnum for C4 {}
#[doc = "Field `C4` reader - Internal. Only to be used through TI provided API."]
pub type C4R = crate::FieldReader<C4>;
impl C4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C4> {
        match self.bits {
            511 => Some(C4::Allones),
            0 => Some(C4::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C4::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C4::Allzeros
    }
}
#[doc = "Field `C4` writer - Internal. Only to be used through TI provided API."]
pub type C4W<'a, REG> = crate::FieldWriter<'a, REG, 9, C4>;
impl<'a, REG> C4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C4::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C4::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c4(&self) -> C4R {
        C4R::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c4(&mut self) -> C4W<Demmafi2Spec> {
        C4W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmafi2Spec;
impl crate::RegisterSpec for Demmafi2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmafi2::R`](R) reader structure"]
impl crate::Readable for Demmafi2Spec {}
#[doc = "`write(|w| ..)` method takes [`demmafi2::W`](W) writer structure"]
impl crate::Writable for Demmafi2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMAFI2 to value 0"]
impl crate::Resettable for Demmafi2Spec {
    const RESET_VALUE: u32 = 0;
}
