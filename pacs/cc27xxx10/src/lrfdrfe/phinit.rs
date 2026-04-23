#[doc = "Register `PHINIT` reader"]
pub type R = crate::R<PhinitSpec>;
#[doc = "Register `PHINIT` writer"]
pub type W = crate::W<PhinitSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Off {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Off> for u8 {
    #[inline(always)]
    fn from(variant: Off) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Off {
    type Ux = u8;
}
impl crate::IsEnum for Off {}
#[doc = "Field `OFF` reader - Internal. Only to be used through TI provided API."]
pub type OffR = crate::FieldReader<Off>;
impl OffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Off> {
        match self.bits {
            255 => Some(Off::Allones),
            0 => Some(Off::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Off::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Off::Allzeros
    }
}
#[doc = "Field `OFF` writer - Internal. Only to be used through TI provided API."]
pub type OffW<'a, REG> = crate::FieldWriter<'a, REG, 8, Off>;
impl<'a, REG> OffW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Off::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Off::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(&self) -> OffR {
        OffR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn off(&mut self) -> OffW<PhinitSpec> {
        OffW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phinit::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phinit::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhinitSpec;
impl crate::RegisterSpec for PhinitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phinit::R`](R) reader structure"]
impl crate::Readable for PhinitSpec {}
#[doc = "`write(|w| ..)` method takes [`phinit::W`](W) writer structure"]
impl crate::Writable for PhinitSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PHINIT to value 0"]
impl crate::Resettable for PhinitSpec {
    const RESET_VALUE: u32 = 0;
}
