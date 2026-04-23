#[doc = "Register `RXFSRP_RXFSWP` reader"]
pub type R = crate::R<RxfsrpRxfswpSpec>;
#[doc = "Register `RXFSRP_RXFSWP` writer"]
pub type W = crate::W<RxfsrpRxfswpSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfswpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfswpPtr> for u16 {
    #[inline(always)]
    fn from(variant: RxfswpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfswpPtr {
    type Ux = u16;
}
impl crate::IsEnum for RxfswpPtr {}
#[doc = "Field `RXFSWP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type RxfswpPtrR = crate::FieldReader<RxfswpPtr>;
impl RxfswpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfswpPtr> {
        match self.bits {
            1023 => Some(RxfswpPtr::Allones),
            0 => Some(RxfswpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfswpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfswpPtr::Allzeros
    }
}
#[doc = "Field `RXFSWP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type RxfswpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, RxfswpPtr>;
impl<'a, REG> RxfswpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfswpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfswpPtr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfsrpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfsrpPtr> for u16 {
    #[inline(always)]
    fn from(variant: RxfsrpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfsrpPtr {
    type Ux = u16;
}
impl crate::IsEnum for RxfsrpPtr {}
#[doc = "Field `RXFSRP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type RxfsrpPtrR = crate::FieldReader<RxfsrpPtr>;
impl RxfsrpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfsrpPtr> {
        match self.bits {
            1023 => Some(RxfsrpPtr::Allones),
            0 => Some(RxfsrpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfsrpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfsrpPtr::Allzeros
    }
}
#[doc = "Field `RXFSRP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type RxfsrpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, RxfsrpPtr>;
impl<'a, REG> RxfsrpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfsrpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfsrpPtr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfswp_ptr(&self) -> RxfswpPtrR {
        RxfswpPtrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfsrp_ptr(&self) -> RxfsrpPtrR {
        RxfsrpPtrR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfswp_ptr(&mut self) -> RxfswpPtrW<RxfsrpRxfswpSpec> {
        RxfswpPtrW::new(self, 0)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfsrp_ptr(&mut self) -> RxfsrpPtrW<RxfsrpRxfswpSpec> {
        RxfsrpPtrW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfsrp_rxfswp::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfsrp_rxfswp::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfsrpRxfswpSpec;
impl crate::RegisterSpec for RxfsrpRxfswpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfsrp_rxfswp::R`](R) reader structure"]
impl crate::Readable for RxfsrpRxfswpSpec {}
#[doc = "`write(|w| ..)` method takes [`rxfsrp_rxfswp::W`](W) writer structure"]
impl crate::Writable for RxfsrpRxfswpSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXFSRP_RXFSWP to value 0"]
impl crate::Resettable for RxfsrpRxfswpSpec {
    const RESET_VALUE: u32 = 0;
}
