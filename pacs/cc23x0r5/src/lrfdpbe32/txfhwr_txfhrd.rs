#[doc = "Register `TXFHWR_TXFHRD` reader"]
pub type R = crate::R<TxfhwrTxfhrdSpec>;
#[doc = "Register `TXFHWR_TXFHRD` writer"]
pub type W = crate::W<TxfhwrTxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfhrdData {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfhrdData> for u16 {
    #[inline(always)]
    fn from(variant: TxfhrdData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfhrdData {
    type Ux = u16;
}
impl crate::IsEnum for TxfhrdData {}
#[doc = "Field `TXFHRD_DATA` reader - Internal. Only to be used through TI provided API."]
pub type TxfhrdDataR = crate::FieldReader<TxfhrdData>;
impl TxfhrdDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfhrdData> {
        match self.bits {
            65535 => Some(TxfhrdData::Allones),
            0 => Some(TxfhrdData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfhrdData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfhrdData::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfhwrData {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfhwrData> for u16 {
    #[inline(always)]
    fn from(variant: TxfhwrData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfhwrData {
    type Ux = u16;
}
impl crate::IsEnum for TxfhwrData {}
#[doc = "Field `TXFHWR_DATA` reader - Internal. Only to be used through TI provided API."]
pub type TxfhwrDataR = crate::FieldReader<TxfhwrData>;
impl TxfhwrDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfhwrData> {
        match self.bits {
            65535 => Some(TxfhwrData::Allones),
            0 => Some(TxfhwrData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfhwrData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfhwrData::Allzeros
    }
}
#[doc = "Field `TXFHWR_DATA` writer - Internal. Only to be used through TI provided API."]
pub type TxfhwrDataW<'a, REG> = crate::FieldWriter<'a, REG, 16, TxfhwrData>;
impl<'a, REG> TxfhwrDataW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TxfhwrData::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TxfhwrData::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfhrd_data(&self) -> TxfhrdDataR {
        TxfhrdDataR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfhwr_data(&self) -> TxfhwrDataR {
        TxfhwrDataR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txfhwr_data(&mut self) -> TxfhwrDataW<TxfhwrTxfhrdSpec> {
        TxfhwrDataW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfhwr_txfhrd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfhwr_txfhrd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfhwrTxfhrdSpec;
impl crate::RegisterSpec for TxfhwrTxfhrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfhwr_txfhrd::R`](R) reader structure"]
impl crate::Readable for TxfhwrTxfhrdSpec {}
#[doc = "`write(|w| ..)` method takes [`txfhwr_txfhrd::W`](W) writer structure"]
impl crate::Writable for TxfhwrTxfhrdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFHWR_TXFHRD to value 0"]
impl crate::Resettable for TxfhwrTxfhrdSpec {
    const RESET_VALUE: u32 = 0;
}
