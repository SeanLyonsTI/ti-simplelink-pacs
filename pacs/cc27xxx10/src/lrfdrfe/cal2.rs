#[doc = "Register `CAL2` reader"]
pub type R = crate::R<Cal2Spec>;
#[doc = "Register `CAL2` writer"]
pub type W = crate::W<Cal2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Ktdcinv {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Ktdcinv> for u16 {
    #[inline(always)]
    fn from(variant: Ktdcinv) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ktdcinv {
    type Ux = u16;
}
impl crate::IsEnum for Ktdcinv {}
#[doc = "Field `KTDCINV` reader - Internal. Only to be used through TI provided API."]
pub type KtdcinvR = crate::FieldReader<Ktdcinv>;
impl KtdcinvR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ktdcinv> {
        match self.bits {
            65535 => Some(Ktdcinv::Allones),
            0 => Some(Ktdcinv::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Ktdcinv::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Ktdcinv::Allzeros
    }
}
#[doc = "Field `KTDCINV` writer - Internal. Only to be used through TI provided API."]
pub type KtdcinvW<'a, REG> = crate::FieldWriter<'a, REG, 16, Ktdcinv>;
impl<'a, REG> KtdcinvW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Ktdcinv::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ktdcinv::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ktdcinv(&self) -> KtdcinvR {
        KtdcinvR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ktdcinv(&mut self) -> KtdcinvW<Cal2Spec> {
        KtdcinvW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cal2Spec;
impl crate::RegisterSpec for Cal2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cal2::R`](R) reader structure"]
impl crate::Readable for Cal2Spec {}
#[doc = "`write(|w| ..)` method takes [`cal2::W`](W) writer structure"]
impl crate::Writable for Cal2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CAL2 to value 0"]
impl crate::Resettable for Cal2Spec {
    const RESET_VALUE: u32 = 0;
}
