#[doc = "Register `MDMSYNCBL` reader"]
pub type R = crate::R<MdmsyncblSpec>;
#[doc = "Register `MDMSYNCBL` writer"]
pub type W = crate::W<MdmsyncblSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Swblsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swblsb> for u16 {
    #[inline(always)]
    fn from(variant: Swblsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swblsb {
    type Ux = u16;
}
impl crate::IsEnum for Swblsb {}
#[doc = "Field `SWBLSB` reader - Internal. Only to be used through TI provided API."]
pub type SwblsbR = crate::FieldReader<Swblsb>;
impl SwblsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swblsb> {
        match self.bits {
            65535 => Some(Swblsb::Allones),
            0 => Some(Swblsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swblsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swblsb::Allzeros
    }
}
#[doc = "Field `SWBLSB` writer - Internal. Only to be used through TI provided API."]
pub type SwblsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Swblsb>;
impl<'a, REG> SwblsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Swblsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Swblsb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swblsb(&self) -> SwblsbR {
        SwblsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swblsb(&mut self) -> SwblsbW<MdmsyncblSpec> {
        SwblsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsyncbl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsyncbl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmsyncblSpec;
impl crate::RegisterSpec for MdmsyncblSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmsyncbl::R`](R) reader structure"]
impl crate::Readable for MdmsyncblSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmsyncbl::W`](W) writer structure"]
impl crate::Writable for MdmsyncblSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMSYNCBL to value 0"]
impl crate::Resettable for MdmsyncblSpec {
    const RESET_VALUE: u32 = 0;
}
