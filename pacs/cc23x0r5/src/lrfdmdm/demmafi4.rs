#[doc = "Register `DEMMAFI4` reader"]
pub type R = crate::R<Demmafi4Spec>;
#[doc = "Register `DEMMAFI4` writer"]
pub type W = crate::W<Demmafi4Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Termval {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Termval> for u8 {
    #[inline(always)]
    fn from(variant: Termval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Termval {
    type Ux = u8;
}
impl crate::IsEnum for Termval {}
#[doc = "Field `TERMVAL` reader - Internal. Only to be used through TI provided API."]
pub type TermvalR = crate::FieldReader<Termval>;
impl TermvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Termval> {
        match self.bits {
            255 => Some(Termval::Allones),
            0 => Some(Termval::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Termval::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Termval::Allzeros
    }
}
#[doc = "Field `TERMVAL` writer - Internal. Only to be used through TI provided API."]
pub type TermvalW<'a, REG> = crate::FieldWriter<'a, REG, 8, Termval>;
impl<'a, REG> TermvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Termval::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Termval::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn termval(&self) -> TermvalR {
        TermvalR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn termval(&mut self) -> TermvalW<Demmafi4Spec> {
        TermvalW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi4::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi4::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmafi4Spec;
impl crate::RegisterSpec for Demmafi4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmafi4::R`](R) reader structure"]
impl crate::Readable for Demmafi4Spec {}
#[doc = "`write(|w| ..)` method takes [`demmafi4::W`](W) writer structure"]
impl crate::Writable for Demmafi4Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMAFI4 to value 0"]
impl crate::Resettable for Demmafi4Spec {
    const RESET_VALUE: u32 = 0;
}
