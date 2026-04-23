#[doc = "Register `TXFWBTHRS` reader"]
pub type R = crate::R<TxfwbthrsSpec>;
#[doc = "Register `TXFWBTHRS` writer"]
pub type W = crate::W<TxfwbthrsSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Bytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Bytes> for u16 {
    #[inline(always)]
    fn from(variant: Bytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bytes {
    type Ux = u16;
}
impl crate::IsEnum for Bytes {}
#[doc = "Field `BYTES` reader - Internal. Only to be used through TI provided API."]
pub type BytesR = crate::FieldReader<Bytes>;
impl BytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Bytes> {
        match self.bits {
            1023 => Some(Bytes::Allones),
            0 => Some(Bytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Bytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Bytes::Allzeros
    }
}
#[doc = "Field `BYTES` writer - Internal. Only to be used through TI provided API."]
pub type BytesW<'a, REG> = crate::FieldWriter<'a, REG, 10, Bytes>;
impl<'a, REG> BytesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Bytes::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Bytes::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bytes(&self) -> BytesR {
        BytesR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bytes(&mut self) -> BytesW<TxfwbthrsSpec> {
        BytesW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwbthrs::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfwbthrs::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfwbthrsSpec;
impl crate::RegisterSpec for TxfwbthrsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfwbthrs::R`](R) reader structure"]
impl crate::Readable for TxfwbthrsSpec {}
#[doc = "`write(|w| ..)` method takes [`txfwbthrs::W`](W) writer structure"]
impl crate::Writable for TxfwbthrsSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFWBTHRS to value 0"]
impl crate::Resettable for TxfwbthrsSpec {
    const RESET_VALUE: u32 = 0;
}
