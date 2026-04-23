#[doc = "Register `DEMFRAC0` reader"]
pub type R = crate::R<Demfrac0Spec>;
#[doc = "Register `DEMFRAC0` writer"]
pub type W = crate::W<Demfrac0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum P15c0 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<P15c0> for u16 {
    #[inline(always)]
    fn from(variant: P15c0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for P15c0 {
    type Ux = u16;
}
impl crate::IsEnum for P15c0 {}
#[doc = "Field `P15C0` reader - Internal. Only to be used through TI provided API."]
pub type P15c0R = crate::FieldReader<P15c0>;
impl P15c0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<P15c0> {
        match self.bits {
            65535 => Some(P15c0::Allones),
            0 => Some(P15c0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == P15c0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == P15c0::Allzeros
    }
}
#[doc = "Field `P15C0` writer - Internal. Only to be used through TI provided API."]
pub type P15c0W<'a, REG> = crate::FieldWriter<'a, REG, 16, P15c0>;
impl<'a, REG> P15c0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(P15c0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(P15c0::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn p15c0(&self) -> P15c0R {
        P15c0R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn p15c0(&mut self) -> P15c0W<Demfrac0Spec> {
        P15c0W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfrac0Spec;
impl crate::RegisterSpec for Demfrac0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfrac0::R`](R) reader structure"]
impl crate::Readable for Demfrac0Spec {}
#[doc = "`write(|w| ..)` method takes [`demfrac0::W`](W) writer structure"]
impl crate::Writable for Demfrac0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFRAC0 to value 0"]
impl crate::Resettable for Demfrac0Spec {
    const RESET_VALUE: u32 = 0;
}
