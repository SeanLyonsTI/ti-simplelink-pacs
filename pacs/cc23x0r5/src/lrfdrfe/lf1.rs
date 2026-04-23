#[doc = "Register `LF1` reader"]
pub type R = crate::R<Lf1Spec>;
#[doc = "Register `LF1` writer"]
pub type W = crate::W<Lf1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Kp {
    #[doc = "16383: Internal. Only to be used through TI provided API."]
    Allones = 16383,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Kp> for u16 {
    #[inline(always)]
    fn from(variant: Kp) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Kp {
    type Ux = u16;
}
impl crate::IsEnum for Kp {}
#[doc = "Field `KP` reader - Internal. Only to be used through TI provided API."]
pub type KpR = crate::FieldReader<Kp>;
impl KpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Kp> {
        match self.bits {
            16383 => Some(Kp::Allones),
            0 => Some(Kp::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Kp::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Kp::Allzeros
    }
}
#[doc = "Field `KP` writer - Internal. Only to be used through TI provided API."]
pub type KpW<'a, REG> = crate::FieldWriter<'a, REG, 14, Kp>;
impl<'a, REG> KpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Kp::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Kp::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn kp(&self) -> KpR {
        KpR::new((self.bits & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn kp(&mut self) -> KpW<Lf1Spec> {
        KpW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lf1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lf1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lf1Spec;
impl crate::RegisterSpec for Lf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lf1::R`](R) reader structure"]
impl crate::Readable for Lf1Spec {}
#[doc = "`write(|w| ..)` method takes [`lf1::W`](W) writer structure"]
impl crate::Writable for Lf1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LF1 to value 0"]
impl crate::Resettable for Lf1Spec {
    const RESET_VALUE: u32 = 0;
}
