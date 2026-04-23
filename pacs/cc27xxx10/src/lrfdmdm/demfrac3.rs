#[doc = "Register `DEMFRAC3` reader"]
pub type R = crate::R<Demfrac3Spec>;
#[doc = "Register `DEMFRAC3` writer"]
pub type W = crate::W<Demfrac3Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Q27c16 {
    #[doc = "4095: Internal. Only to be used through TI provided API."]
    Allones = 4095,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Q27c16> for u16 {
    #[inline(always)]
    fn from(variant: Q27c16) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Q27c16 {
    type Ux = u16;
}
impl crate::IsEnum for Q27c16 {}
#[doc = "Field `Q27C16` reader - Internal. Only to be used through TI provided API."]
pub type Q27c16R = crate::FieldReader<Q27c16>;
impl Q27c16R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Q27c16> {
        match self.bits {
            4095 => Some(Q27c16::Allones),
            0 => Some(Q27c16::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Q27c16::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Q27c16::Allzeros
    }
}
#[doc = "Field `Q27C16` writer - Internal. Only to be used through TI provided API."]
pub type Q27c16W<'a, REG> = crate::FieldWriter<'a, REG, 12, Q27c16>;
impl<'a, REG> Q27c16W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Q27c16::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Q27c16::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn q27c16(&self) -> Q27c16R {
        Q27c16R::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn q27c16(&mut self) -> Q27c16W<Demfrac3Spec> {
        Q27c16W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfrac3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfrac3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfrac3Spec;
impl crate::RegisterSpec for Demfrac3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfrac3::R`](R) reader structure"]
impl crate::Readable for Demfrac3Spec {}
#[doc = "`write(|w| ..)` method takes [`demfrac3::W`](W) writer structure"]
impl crate::Writable for Demfrac3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFRAC3 to value 0"]
impl crate::Resettable for Demfrac3Spec {
    const RESET_VALUE: u32 = 0;
}
