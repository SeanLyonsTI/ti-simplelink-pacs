#[doc = "Register `RXFHWR_RXFHRD` reader"]
pub type R = crate::R<RxfhwrRxfhrdSpec>;
#[doc = "Register `RXFHWR_RXFHRD` writer"]
pub type W = crate::W<RxfhwrRxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfhrdData {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfhrdData> for u16 {
    #[inline(always)]
    fn from(variant: RxfhrdData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfhrdData {
    type Ux = u16;
}
impl crate::IsEnum for RxfhrdData {}
#[doc = "Field `RXFHRD_DATA` reader - Internal. Only to be used through TI provided API."]
pub type RxfhrdDataR = crate::FieldReader<RxfhrdData>;
impl RxfhrdDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfhrdData> {
        match self.bits {
            65535 => Some(RxfhrdData::Allones),
            0 => Some(RxfhrdData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfhrdData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfhrdData::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfhwrData {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfhwrData> for u16 {
    #[inline(always)]
    fn from(variant: RxfhwrData) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfhwrData {
    type Ux = u16;
}
impl crate::IsEnum for RxfhwrData {}
#[doc = "Field `RXFHWR_DATA` reader - Internal. Only to be used through TI provided API."]
pub type RxfhwrDataR = crate::FieldReader<RxfhwrData>;
impl RxfhwrDataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfhwrData> {
        match self.bits {
            65535 => Some(RxfhwrData::Allones),
            0 => Some(RxfhwrData::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfhwrData::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfhwrData::Allzeros
    }
}
#[doc = "Field `RXFHWR_DATA` writer - Internal. Only to be used through TI provided API."]
pub type RxfhwrDataW<'a, REG> = crate::FieldWriter<'a, REG, 16, RxfhwrData>;
impl<'a, REG> RxfhwrDataW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RxfhwrData::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RxfhwrData::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfhrd_data(&self) -> RxfhrdDataR {
        RxfhrdDataR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfhwr_data(&self) -> RxfhwrDataR {
        RxfhwrDataR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxfhwr_data(&mut self) -> RxfhwrDataW<RxfhwrRxfhrdSpec> {
        RxfhwrDataW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfhwr_rxfhrd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfhwr_rxfhrd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfhwrRxfhrdSpec;
impl crate::RegisterSpec for RxfhwrRxfhrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfhwr_rxfhrd::R`](R) reader structure"]
impl crate::Readable for RxfhwrRxfhrdSpec {}
#[doc = "`write(|w| ..)` method takes [`rxfhwr_rxfhrd::W`](W) writer structure"]
impl crate::Writable for RxfhwrRxfhrdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXFHWR_RXFHRD to value 0"]
impl crate::Resettable for RxfhwrRxfhrdSpec {
    const RESET_VALUE: u32 = 0;
}
