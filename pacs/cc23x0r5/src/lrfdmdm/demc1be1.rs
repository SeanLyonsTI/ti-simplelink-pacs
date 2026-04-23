#[doc = "Register `DEMC1BE1` reader"]
pub type R = crate::R<Demc1be1Spec>;
#[doc = "Register `DEMC1BE1` writer"]
pub type W = crate::W<Demc1be1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Thresholda {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Thresholda> for u8 {
    #[inline(always)]
    fn from(variant: Thresholda) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Thresholda {
    type Ux = u8;
}
impl crate::IsEnum for Thresholda {}
#[doc = "Field `THRESHOLDA` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdaR = crate::FieldReader<Thresholda>;
impl ThresholdaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Thresholda> {
        match self.bits {
            255 => Some(Thresholda::Allones),
            0 => Some(Thresholda::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Thresholda::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Thresholda::Allzeros
    }
}
#[doc = "Field `THRESHOLDA` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdaW<'a, REG> = crate::FieldWriter<'a, REG, 8, Thresholda>;
impl<'a, REG> ThresholdaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholda::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholda::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Thresholdb {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Thresholdb> for u8 {
    #[inline(always)]
    fn from(variant: Thresholdb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Thresholdb {
    type Ux = u8;
}
impl crate::IsEnum for Thresholdb {}
#[doc = "Field `THRESHOLDB` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdbR = crate::FieldReader<Thresholdb>;
impl ThresholdbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Thresholdb> {
        match self.bits {
            255 => Some(Thresholdb::Allones),
            0 => Some(Thresholdb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Thresholdb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Thresholdb::Allzeros
    }
}
#[doc = "Field `THRESHOLDB` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdbW<'a, REG> = crate::FieldWriter<'a, REG, 8, Thresholdb>;
impl<'a, REG> ThresholdbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholdb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholdb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholda(&self) -> ThresholdaR {
        ThresholdaR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdb(&self) -> ThresholdbR {
        ThresholdbR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn thresholda(&mut self) -> ThresholdaW<Demc1be1Spec> {
        ThresholdaW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn thresholdb(&mut self) -> ThresholdbW<Demc1be1Spec> {
        ThresholdbW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be1Spec;
impl crate::RegisterSpec for Demc1be1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be1::R`](R) reader structure"]
impl crate::Readable for Demc1be1Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be1::W`](W) writer structure"]
impl crate::Writable for Demc1be1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMC1BE1 to value 0"]
impl crate::Resettable for Demc1be1Spec {
    const RESET_VALUE: u32 = 0;
}
