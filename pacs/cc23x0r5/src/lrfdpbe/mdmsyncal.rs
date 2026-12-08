#[doc = "Register `MDMSYNCAL` reader"]
pub type R = crate::R<MdmsyncalSpec>;
#[doc = "Register `MDMSYNCAL` writer"]
pub type W = crate::W<MdmsyncalSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Swalsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swalsb> for u16 {
    #[inline(always)]
    fn from(variant: Swalsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swalsb {
    type Ux = u16;
}
impl crate::IsEnum for Swalsb {}
#[doc = "Field `SWALSB` reader - Internal. Only to be used through TI provided API."]
pub type SwalsbR = crate::FieldReader<Swalsb>;
impl SwalsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swalsb> {
        match self.bits {
            65535 => Some(Swalsb::Allones),
            0 => Some(Swalsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swalsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swalsb::Allzeros
    }
}
#[doc = "Field `SWALSB` writer - Internal. Only to be used through TI provided API."]
pub type SwalsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Swalsb>;
impl<'a, REG> SwalsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Swalsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Swalsb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swalsb(&self) -> SwalsbR {
        SwalsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swalsb(&mut self) -> SwalsbW<'_, MdmsyncalSpec> {
        SwalsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`mdmsyncal::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mdmsyncal::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmsyncalSpec;
impl crate::RegisterSpec for MdmsyncalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmsyncal::R`](R) reader structure"]
impl crate::Readable for MdmsyncalSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmsyncal::W`](W) writer structure"]
impl crate::Writable for MdmsyncalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MDMSYNCAL to value 0"]
impl crate::Resettable for MdmsyncalSpec {}
