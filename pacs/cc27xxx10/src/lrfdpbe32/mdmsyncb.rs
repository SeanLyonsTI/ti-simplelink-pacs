#[doc = "Register `MDMSYNCB` reader"]
pub type R = crate::R<MdmsyncbSpec>;
#[doc = "Register `MDMSYNCB` writer"]
pub type W = crate::W<MdmsyncbSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Swb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swb> for u32 {
    #[inline(always)]
    fn from(variant: Swb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swb {
    type Ux = u32;
}
impl crate::IsEnum for Swb {}
#[doc = "Field `SWB` reader - Internal. Only to be used through TI provided API."]
pub type SwbR = crate::FieldReader<Swb>;
impl SwbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swb> {
        match self.bits {
            65535 => Some(Swb::Allones),
            0 => Some(Swb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swb::Allzeros
    }
}
#[doc = "Field `SWB` writer - Internal. Only to be used through TI provided API."]
pub type SwbW<'a, REG> = crate::FieldWriter<'a, REG, 32, Swb>;
impl<'a, REG> SwbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Swb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Swb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swb(&self) -> SwbR {
        SwbR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swb(&mut self) -> SwbW<MdmsyncbSpec> {
        SwbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncb::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncb::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmsyncbSpec;
impl crate::RegisterSpec for MdmsyncbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmsyncb::R`](R) reader structure"]
impl crate::Readable for MdmsyncbSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmsyncb::W`](W) writer structure"]
impl crate::Writable for MdmsyncbSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMSYNCB to value 0"]
impl crate::Resettable for MdmsyncbSpec {
    const RESET_VALUE: u32 = 0;
}
