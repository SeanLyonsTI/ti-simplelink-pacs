#[doc = "Register `MOD1` reader"]
pub type R = crate::R<Mod1Spec>;
#[doc = "Register `MOD1` writer"]
pub type W = crate::W<Mod1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Foff {
    #[doc = "4095: Internal. Only to be used through TI provided API."]
    Allones = 4095,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Foff> for u16 {
    #[inline(always)]
    fn from(variant: Foff) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Foff {
    type Ux = u16;
}
impl crate::IsEnum for Foff {}
#[doc = "Field `FOFF` reader - Internal. Only to be used through TI provided API."]
pub type FoffR = crate::FieldReader<Foff>;
impl FoffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Foff> {
        match self.bits {
            4095 => Some(Foff::Allones),
            0 => Some(Foff::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Foff::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Foff::Allzeros
    }
}
#[doc = "Field `FOFF` writer - Internal. Only to be used through TI provided API."]
pub type FoffW<'a, REG> = crate::FieldWriter<'a, REG, 12, Foff>;
impl<'a, REG> FoffW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Foff::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Foff::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn foff(&self) -> FoffR {
        FoffR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn foff(&mut self) -> FoffW<Mod1Spec> {
        FoffW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mod1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mod1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mod1Spec;
impl crate::RegisterSpec for Mod1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mod1::R`](R) reader structure"]
impl crate::Readable for Mod1Spec {}
#[doc = "`write(|w| ..)` method takes [`mod1::W`](W) writer structure"]
impl crate::Writable for Mod1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MOD1 to value 0"]
impl crate::Resettable for Mod1Spec {
    const RESET_VALUE: u32 = 0;
}
