#[doc = "Register `REFDIV` reader"]
pub type R = crate::R<RefdivSpec>;
#[doc = "Register `REFDIV` writer"]
pub type W = crate::W<RefdivSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Load {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Load> for u16 {
    #[inline(always)]
    fn from(variant: Load) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Load {
    type Ux = u16;
}
impl crate::IsEnum for Load {}
#[doc = "Field `LOAD` reader - Internal. Only to be used through TI provided API."]
pub type LoadR = crate::FieldReader<Load>;
impl LoadR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Load> {
        match self.bits {
            65535 => Some(Load::Allones),
            0 => Some(Load::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Load::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Load::Allzeros
    }
}
#[doc = "Field `LOAD` writer - Internal. Only to be used through TI provided API."]
pub type LoadW<'a, REG> = crate::FieldWriter<'a, REG, 16, Load>;
impl<'a, REG> LoadW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Load::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Load::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn load(&self) -> LoadR {
        LoadR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn load(&mut self) -> LoadW<RefdivSpec> {
        LoadW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`refdiv::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`refdiv::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RefdivSpec;
impl crate::RegisterSpec for RefdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`refdiv::R`](R) reader structure"]
impl crate::Readable for RefdivSpec {}
#[doc = "`write(|w| ..)` method takes [`refdiv::W`](W) writer structure"]
impl crate::Writable for RefdivSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets REFDIV to value 0"]
impl crate::Resettable for RefdivSpec {
    const RESET_VALUE: u32 = 0;
}
