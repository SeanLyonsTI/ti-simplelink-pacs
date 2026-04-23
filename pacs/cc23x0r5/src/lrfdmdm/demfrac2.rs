#[doc = "Register `DEMFRAC2` reader"]
pub type R = crate::R<Demfrac2Spec>;
#[doc = "Register `DEMFRAC2` writer"]
pub type W = crate::W<Demfrac2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Q15c0 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Q15c0> for u16 {
    #[inline(always)]
    fn from(variant: Q15c0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Q15c0 {
    type Ux = u16;
}
impl crate::IsEnum for Q15c0 {}
#[doc = "Field `Q15C0` reader - Internal. Only to be used through TI provided API."]
pub type Q15c0R = crate::FieldReader<Q15c0>;
impl Q15c0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Q15c0> {
        match self.bits {
            65535 => Some(Q15c0::Allones),
            0 => Some(Q15c0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Q15c0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Q15c0::Allzeros
    }
}
#[doc = "Field `Q15C0` writer - Internal. Only to be used through TI provided API."]
pub type Q15c0W<'a, REG> = crate::FieldWriter<'a, REG, 16, Q15c0>;
impl<'a, REG> Q15c0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Q15c0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Q15c0::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn q15c0(&self) -> Q15c0R {
        Q15c0R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn q15c0(&mut self) -> Q15c0W<Demfrac2Spec> {
        Q15c0W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfrac2Spec;
impl crate::RegisterSpec for Demfrac2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfrac2::R`](R) reader structure"]
impl crate::Readable for Demfrac2Spec {}
#[doc = "`write(|w| ..)` method takes [`demfrac2::W`](W) writer structure"]
impl crate::Writable for Demfrac2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFRAC2 to value 0"]
impl crate::Resettable for Demfrac2Spec {
    const RESET_VALUE: u32 = 0;
}
