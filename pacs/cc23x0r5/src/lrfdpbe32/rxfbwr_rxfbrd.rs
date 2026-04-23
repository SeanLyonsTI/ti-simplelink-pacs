#[doc = "Register `RXFBWR_RXFBRD` reader"]
pub type R = crate::R<RxfbwrRxfbrdSpec>;
#[doc = "Register `RXFBWR_RXFBRD` writer"]
pub type W = crate::W<RxfbwrRxfbrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RxfbrdData {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfbrdData> for u8 {
    #[inline(always)]
    fn from(variant: RxfbrdData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfbrdData {
    type Ux = u8;
}
impl crate::IsEnum for RxfbrdData {}
#[doc = "Field `RXFBRD_DATA` reader - Internal. Only to be used through TI provided API."]
pub type RxfbrdDataR = crate::FieldReader<RxfbrdData>;
impl RxfbrdDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfbrdData> {
        match self.bits {
            255 => Some(RxfbrdData::Allones),
            0 => Some(RxfbrdData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfbrdData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfbrdData::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RxfbwrData {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfbwrData> for u8 {
    #[inline(always)]
    fn from(variant: RxfbwrData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfbwrData {
    type Ux = u8;
}
impl crate::IsEnum for RxfbwrData {}
#[doc = "Field `RXFBWR_DATA` reader - Internal. Only to be used through TI provided API."]
pub type RxfbwrDataR = crate::FieldReader<RxfbwrData>;
impl RxfbwrDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfbwrData> {
        match self.bits {
            255 => Some(RxfbwrData::Allones),
            0 => Some(RxfbwrData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfbwrData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfbwrData::Allzeros
    }
}
#[doc = "Field `RXFBWR_DATA` writer - Internal. Only to be used through TI provided API."]
pub type RxfbwrDataW<'a, REG> = crate::FieldWriter<'a, REG, 8, RxfbwrData>;
impl<'a, REG> RxfbwrDataW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfbwrData::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfbwrData::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfbrd_data(&self) -> RxfbrdDataR {
        RxfbrdDataR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfbwr_data(&self) -> RxfbwrDataR {
        RxfbwrDataR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfbwr_data(&mut self) -> RxfbwrDataW<RxfbwrRxfbrdSpec> {
        RxfbwrDataW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfbwr_rxfbrd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfbwr_rxfbrd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfbwrRxfbrdSpec;
impl crate::RegisterSpec for RxfbwrRxfbrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfbwr_rxfbrd::R`](R) reader structure"]
impl crate::Readable for RxfbwrRxfbrdSpec {}
#[doc = "`write(|w| ..)` method takes [`rxfbwr_rxfbrd::W`](W) writer structure"]
impl crate::Writable for RxfbwrRxfbrdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXFBWR_RXFBRD to value 0"]
impl crate::Resettable for RxfbwrRxfbrdSpec {
    const RESET_VALUE: u32 = 0;
}
