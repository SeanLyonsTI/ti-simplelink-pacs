#[doc = "Register `TXFRP_TXFWP` reader"]
pub type R = crate::R<TxfrpTxfwpSpec>;
#[doc = "Register `TXFRP_TXFWP` writer"]
pub type W = crate::W<TxfrpTxfwpSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfwpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfwpPtr> for u16 {
    #[inline(always)]
    fn from(variant: TxfwpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfwpPtr {
    type Ux = u16;
}
impl crate::IsEnum for TxfwpPtr {}
#[doc = "Field `TXFWP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type TxfwpPtrR = crate::FieldReader<TxfwpPtr>;
impl TxfwpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfwpPtr> {
        match self.bits {
            1023 => Some(TxfwpPtr::Allones),
            0 => Some(TxfwpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfwpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfwpPtr::Allzeros
    }
}
#[doc = "Field `TXFWP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type TxfwpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, TxfwpPtr>;
impl<'a, REG> TxfwpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TxfwpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfwpPtr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfrpPtr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfrpPtr> for u16 {
    #[inline(always)]
    fn from(variant: TxfrpPtr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfrpPtr {
    type Ux = u16;
}
impl crate::IsEnum for TxfrpPtr {}
#[doc = "Field `TXFRP_PTR` reader - Internal. Only to be used through TI provided API."]
pub type TxfrpPtrR = crate::FieldReader<TxfrpPtr>;
impl TxfrpPtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfrpPtr> {
        match self.bits {
            1023 => Some(TxfrpPtr::Allones),
            0 => Some(TxfrpPtr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfrpPtr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfrpPtr::Allzeros
    }
}
#[doc = "Field `TXFRP_PTR` writer - Internal. Only to be used through TI provided API."]
pub type TxfrpPtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, TxfrpPtr>;
impl<'a, REG> TxfrpPtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TxfrpPtr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfrpPtr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfwp_ptr(&self) -> TxfwpPtrR {
        TxfwpPtrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfrp_ptr(&self) -> TxfrpPtrR {
        TxfrpPtrR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfwp_ptr(&mut self) -> TxfwpPtrW<TxfrpTxfwpSpec> {
        TxfwpPtrW::new(self, 0)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfrp_ptr(&mut self) -> TxfrpPtrW<TxfrpTxfwpSpec> {
        TxfrpPtrW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfrp_txfwp::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfrp_txfwp::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfrpTxfwpSpec;
impl crate::RegisterSpec for TxfrpTxfwpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfrp_txfwp::R`](R) reader structure"]
impl crate::Readable for TxfrpTxfwpSpec {}
#[doc = "`write(|w| ..)` method takes [`txfrp_txfwp::W`](W) writer structure"]
impl crate::Writable for TxfrpTxfwpSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFRP_TXFWP to value 0"]
impl crate::Resettable for TxfrpTxfwpSpec {
    const RESET_VALUE: u32 = 0;
}
