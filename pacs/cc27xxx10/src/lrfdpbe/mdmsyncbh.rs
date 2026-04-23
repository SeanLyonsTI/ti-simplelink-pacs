#[doc = "Register `MDMSYNCBH` reader"]
pub type R = crate::R<MdmsyncbhSpec>;
#[doc = "Register `MDMSYNCBH` writer"]
pub type W = crate::W<MdmsyncbhSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Swbmsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swbmsb> for u16 {
    #[inline(always)]
    fn from(variant: Swbmsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swbmsb {
    type Ux = u16;
}
impl crate::IsEnum for Swbmsb {}
#[doc = "Field `SWBMSB` reader - Internal. Only to be used through TI provided API."]
pub type SwbmsbR = crate::FieldReader<Swbmsb>;
impl SwbmsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swbmsb> {
        match self.bits {
            65535 => Some(Swbmsb::Allones),
            0 => Some(Swbmsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swbmsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swbmsb::Allzeros
    }
}
#[doc = "Field `SWBMSB` writer - Internal. Only to be used through TI provided API."]
pub type SwbmsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Swbmsb>;
impl<'a, REG> SwbmsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Swbmsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Swbmsb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swbmsb(&self) -> SwbmsbR {
        SwbmsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swbmsb(&mut self) -> SwbmsbW<MdmsyncbhSpec> {
        SwbmsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncbh::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncbh::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmsyncbhSpec;
impl crate::RegisterSpec for MdmsyncbhSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmsyncbh::R`](R) reader structure"]
impl crate::Readable for MdmsyncbhSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmsyncbh::W`](W) writer structure"]
impl crate::Writable for MdmsyncbhSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMSYNCBH to value 0"]
impl crate::Resettable for MdmsyncbhSpec {
    const RESET_VALUE: u32 = 0;
}
