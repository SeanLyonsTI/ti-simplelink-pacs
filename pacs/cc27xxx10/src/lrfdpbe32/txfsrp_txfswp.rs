#[doc = "Register `TXFSRP_TXFSWP` reader"]
pub type R = crate::R<TxfsrpTxfswpSpec>;
#[doc = "Register `TXFSRP_TXFSWP` writer"]
pub type W = crate::W<TxfsrpTxfswpSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfswpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfswpPtr> for u16 {
    #[inline(always)]
    fn from(variant: TxfswpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfswpPtr {
    type Ux = u16;
}
impl crate::IsEnum for TxfswpPtr {}
#[doc = "Field `TXFSWP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type TxfswpPtrR = crate::FieldReader<TxfswpPtr>;
impl TxfswpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfswpPtr> {
        match self.bits {
            1023 => Some(TxfswpPtr::Allones),
            0 => Some(TxfswpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfswpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfswpPtr::Allzeros
    }
}
#[doc = "Field `TXFSWP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type TxfswpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, TxfswpPtr>;
impl<'a, REG> TxfswpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TxfswpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfswpPtr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfsrpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones2 = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfsrpPtr> for u16 {
    #[inline(always)]
    fn from(variant: TxfsrpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfsrpPtr {
    type Ux = u16;
}
impl crate::IsEnum for TxfsrpPtr {}
#[doc = "Field `TXFSRP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type TxfsrpPtrR = crate::FieldReader<TxfsrpPtr>;
impl TxfsrpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfsrpPtr> {
        match self.bits {
            1023 => Some(TxfsrpPtr::Allones2),
            0 => Some(TxfsrpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones_2(&self) -> bool {
        *self == TxfsrpPtr::Allones2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfsrpPtr::Allzeros
    }
}
#[doc = "Field `TXFSRP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type TxfsrpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, TxfsrpPtr>;
impl<'a, REG> TxfsrpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones_2(self) -> &'a mut crate::W<REG> {
        self.variant(TxfsrpPtr::Allones2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfsrpPtr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfswp_ptr(&self) -> TxfswpPtrR {
        TxfswpPtrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfsrp_ptr(&self) -> TxfsrpPtrR {
        TxfsrpPtrR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfswp_ptr(&mut self) -> TxfswpPtrW<TxfsrpTxfswpSpec> {
        TxfswpPtrW::new(self, 0)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfsrp_ptr(&mut self) -> TxfsrpPtrW<TxfsrpTxfswpSpec> {
        TxfsrpPtrW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfsrp_txfswp::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfsrp_txfswp::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfsrpTxfswpSpec;
impl crate::RegisterSpec for TxfsrpTxfswpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfsrp_txfswp::R`](R) reader structure"]
impl crate::Readable for TxfsrpTxfswpSpec {}
#[doc = "`write(|w| ..)` method takes [`txfsrp_txfswp::W`](W) writer structure"]
impl crate::Writable for TxfsrpTxfswpSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFSRP_TXFSWP to value 0"]
impl crate::Resettable for TxfsrpTxfswpSpec {
    const RESET_VALUE: u32 = 0;
}
