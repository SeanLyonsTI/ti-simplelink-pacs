#[doc = "Register `TXFBWR_TXFBRD` reader"]
pub type R = crate::R<TxfbwrTxfbrdSpec>;
#[doc = "Register `TXFBWR_TXFBRD` writer"]
pub type W = crate::W<TxfbwrTxfbrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TxfbrdData {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfbrdData> for u8 {
    #[inline(always)]
    fn from(variant: TxfbrdData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfbrdData {
    type Ux = u8;
}
impl crate::IsEnum for TxfbrdData {}
#[doc = "Field `TXFBRD_DATA` reader - Internal. Only to be used through TI provided API."]
pub type TxfbrdDataR = crate::FieldReader<TxfbrdData>;
impl TxfbrdDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfbrdData> {
        match self.bits {
            255 => Some(TxfbrdData::Allones),
            0 => Some(TxfbrdData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfbrdData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfbrdData::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TxfbwrData {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfbwrData> for u8 {
    #[inline(always)]
    fn from(variant: TxfbwrData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfbwrData {
    type Ux = u8;
}
impl crate::IsEnum for TxfbwrData {}
#[doc = "Field `TXFBWR_DATA` reader - Internal. Only to be used through TI provided API."]
pub type TxfbwrDataR = crate::FieldReader<TxfbwrData>;
impl TxfbwrDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfbwrData> {
        match self.bits {
            255 => Some(TxfbwrData::Allones),
            0 => Some(TxfbwrData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfbwrData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfbwrData::Allzeros
    }
}
#[doc = "Field `TXFBWR_DATA` writer - Internal. Only to be used through TI provided API."]
pub type TxfbwrDataW<'a, REG> = crate::FieldWriter<'a, REG, 8, TxfbwrData>;
impl<'a, REG> TxfbwrDataW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TxfbwrData::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfbwrData::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfbrd_data(&self) -> TxfbrdDataR {
        TxfbrdDataR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfbwr_data(&self) -> TxfbwrDataR {
        TxfbwrDataR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfbwr_data(&mut self) -> TxfbwrDataW<TxfbwrTxfbrdSpec> {
        TxfbwrDataW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfbwr_txfbrd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfbwr_txfbrd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfbwrTxfbrdSpec;
impl crate::RegisterSpec for TxfbwrTxfbrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfbwr_txfbrd::R`](R) reader structure"]
impl crate::Readable for TxfbwrTxfbrdSpec {}
#[doc = "`write(|w| ..)` method takes [`txfbwr_txfbrd::W`](W) writer structure"]
impl crate::Writable for TxfbwrTxfbrdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFBWR_TXFBRD to value 0"]
impl crate::Resettable for TxfbwrTxfbrdSpec {
    const RESET_VALUE: u32 = 0;
}
