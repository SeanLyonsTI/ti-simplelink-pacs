#[doc = "Register `RXFRP_RXFWP` reader"]
pub type R = crate::R<RxfrpRxfwpSpec>;
#[doc = "Register `RXFRP_RXFWP` writer"]
pub type W = crate::W<RxfrpRxfwpSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfwpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfwpPtr> for u16 {
    #[inline(always)]
    fn from(variant: RxfwpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfwpPtr {
    type Ux = u16;
}
impl crate::IsEnum for RxfwpPtr {}
#[doc = "Field `RXFWP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type RxfwpPtrR = crate::FieldReader<RxfwpPtr>;
impl RxfwpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfwpPtr> {
        match self.bits {
            1023 => Some(RxfwpPtr::Allones),
            0 => Some(RxfwpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfwpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfwpPtr::Allzeros
    }
}
#[doc = "Field `RXFWP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type RxfwpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, RxfwpPtr>;
impl<'a, REG> RxfwpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfwpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfwpPtr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfrpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfrpPtr> for u16 {
    #[inline(always)]
    fn from(variant: RxfrpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfrpPtr {
    type Ux = u16;
}
impl crate::IsEnum for RxfrpPtr {}
#[doc = "Field `RXFRP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type RxfrpPtrR = crate::FieldReader<RxfrpPtr>;
impl RxfrpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfrpPtr> {
        match self.bits {
            1023 => Some(RxfrpPtr::Allones),
            0 => Some(RxfrpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfrpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfrpPtr::Allzeros
    }
}
#[doc = "Field `RXFRP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type RxfrpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, RxfrpPtr>;
impl<'a, REG> RxfrpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfrpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfrpPtr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfwp_ptr(&self) -> RxfwpPtrR {
        RxfwpPtrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfrp_ptr(&self) -> RxfrpPtrR {
        RxfrpPtrR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfwp_ptr(&mut self) -> RxfwpPtrW<RxfrpRxfwpSpec> {
        RxfwpPtrW::new(self, 0)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfrp_ptr(&mut self) -> RxfrpPtrW<RxfrpRxfwpSpec> {
        RxfrpPtrW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfrp_rxfwp::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfrp_rxfwp::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfrpRxfwpSpec;
impl crate::RegisterSpec for RxfrpRxfwpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfrp_rxfwp::R`](R) reader structure"]
impl crate::Readable for RxfrpRxfwpSpec {}
#[doc = "`write(|w| ..)` method takes [`rxfrp_rxfwp::W`](W) writer structure"]
impl crate::Writable for RxfrpRxfwpSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXFRP_RXFWP to value 0"]
impl crate::Resettable for RxfrpRxfwpSpec {
    const RESET_VALUE: u32 = 0;
}
