#[doc = "Register `TXFWBTHRS_RXFRBTHRS` reader"]
pub type R = crate::R<TxfwbthrsRxfrbthrsSpec>;
#[doc = "Register `TXFWBTHRS_RXFRBTHRS` writer"]
pub type W = crate::W<TxfwbthrsRxfrbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfrbthrsBytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfrbthrsBytes> for u16 {
    #[inline(always)]
    fn from(variant: RxfrbthrsBytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfrbthrsBytes {
    type Ux = u16;
}
impl crate::IsEnum for RxfrbthrsBytes {}
#[doc = "Field `RXFRBTHRS_BYTES` reader - Internal. Only to be used through TI provided API."]
pub type RxfrbthrsBytesR = crate::FieldReader<RxfrbthrsBytes>;
impl RxfrbthrsBytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfrbthrsBytes> {
        match self.bits {
            1023 => Some(RxfrbthrsBytes::Allones),
            0 => Some(RxfrbthrsBytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfrbthrsBytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfrbthrsBytes::Allzeros
    }
}
#[doc = "Field `RXFRBTHRS_BYTES` writer - Internal. Only to be used through TI provided API."]
pub type RxfrbthrsBytesW<'a, REG> = crate::FieldWriter<'a, REG, 10, RxfrbthrsBytes>;
impl<'a, REG> RxfrbthrsBytesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfrbthrsBytes::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfrbthrsBytes::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfwbthrsBytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfwbthrsBytes> for u16 {
    #[inline(always)]
    fn from(variant: TxfwbthrsBytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfwbthrsBytes {
    type Ux = u16;
}
impl crate::IsEnum for TxfwbthrsBytes {}
#[doc = "Field `TXFWBTHRS_BYTES` reader - Internal. Only to be used through TI provided API."]
pub type TxfwbthrsBytesR = crate::FieldReader<TxfwbthrsBytes>;
impl TxfwbthrsBytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfwbthrsBytes> {
        match self.bits {
            1023 => Some(TxfwbthrsBytes::Allones),
            0 => Some(TxfwbthrsBytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfwbthrsBytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfwbthrsBytes::Allzeros
    }
}
#[doc = "Field `TXFWBTHRS_BYTES` writer - Internal. Only to be used through TI provided API."]
pub type TxfwbthrsBytesW<'a, REG> = crate::FieldWriter<'a, REG, 10, TxfwbthrsBytes>;
impl<'a, REG> TxfwbthrsBytesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TxfwbthrsBytes::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfwbthrsBytes::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfrbthrs_bytes(&self) -> RxfrbthrsBytesR {
        RxfrbthrsBytesR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfwbthrs_bytes(&self) -> TxfwbthrsBytesR {
        TxfwbthrsBytesR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfrbthrs_bytes(&mut self) -> RxfrbthrsBytesW<TxfwbthrsRxfrbthrsSpec> {
        RxfrbthrsBytesW::new(self, 0)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfwbthrs_bytes(&mut self) -> TxfwbthrsBytesW<TxfwbthrsRxfrbthrsSpec> {
        TxfwbthrsBytesW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwbthrs_rxfrbthrs::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfwbthrs_rxfrbthrs::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfwbthrsRxfrbthrsSpec;
impl crate::RegisterSpec for TxfwbthrsRxfrbthrsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfwbthrs_rxfrbthrs::R`](R) reader structure"]
impl crate::Readable for TxfwbthrsRxfrbthrsSpec {}
#[doc = "`write(|w| ..)` method takes [`txfwbthrs_rxfrbthrs::W`](W) writer structure"]
impl crate::Writable for TxfwbthrsRxfrbthrsSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFWBTHRS_RXFRBTHRS to value 0"]
impl crate::Resettable for TxfwbthrsRxfrbthrsSpec {
    const RESET_VALUE: u32 = 0;
}
