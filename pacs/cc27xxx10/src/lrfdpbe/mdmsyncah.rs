#[doc = "Register `MDMSYNCAH` reader"]
pub type R = crate::R<MdmsyncahSpec>;
#[doc = "Register `MDMSYNCAH` writer"]
pub type W = crate::W<MdmsyncahSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Swamsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swamsb> for u16 {
    #[inline(always)]
    fn from(variant: Swamsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swamsb {
    type Ux = u16;
}
impl crate::IsEnum for Swamsb {}
#[doc = "Field `SWAMSB` reader - Internal. Only to be used through TI provided API."]
pub type SwamsbR = crate::FieldReader<Swamsb>;
impl SwamsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swamsb> {
        match self.bits {
            65535 => Some(Swamsb::Allones),
            0 => Some(Swamsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swamsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swamsb::Allzeros
    }
}
#[doc = "Field `SWAMSB` writer - Internal. Only to be used through TI provided API."]
pub type SwamsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Swamsb>;
impl<'a, REG> SwamsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Swamsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Swamsb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swamsb(&self) -> SwamsbR {
        SwamsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swamsb(&mut self) -> SwamsbW<'_, MdmsyncahSpec> {
        SwamsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`mdmsyncah::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mdmsyncah::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmsyncahSpec;
impl crate::RegisterSpec for MdmsyncahSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmsyncah::R`](R) reader structure"]
impl crate::Readable for MdmsyncahSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmsyncah::W`](W) writer structure"]
impl crate::Writable for MdmsyncahSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MDMSYNCAH to value 0"]
impl crate::Resettable for MdmsyncahSpec {}
