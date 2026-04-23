#[doc = "Register `RFECMDIN_RFECMDOUT` reader"]
pub type R = crate::R<RfecmdinRfecmdoutSpec>;
#[doc = "Register `RFECMDIN_RFECMDOUT` writer"]
pub type W = crate::W<RfecmdinRfecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RfecmdoutVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RfecmdoutVal> for u8 {
    #[inline(always)]
    fn from(variant: RfecmdoutVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RfecmdoutVal {
    type Ux = u8;
}
impl crate::IsEnum for RfecmdoutVal {}
#[doc = "Field `RFECMDOUT_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdoutValR = crate::FieldReader<RfecmdoutVal>;
impl RfecmdoutValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RfecmdoutVal> {
        match self.bits {
            15 => Some(RfecmdoutVal::Allones),
            0 => Some(RfecmdoutVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RfecmdoutVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RfecmdoutVal::Allzeros
    }
}
#[doc = "Field `RFECMDOUT_VAL` writer - Internal. Only to be used through TI provided API."]
pub type RfecmdoutValW<'a, REG> = crate::FieldWriter<'a, REG, 4, RfecmdoutVal>;
impl<'a, REG> RfecmdoutValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RfecmdoutVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RfecmdoutVal::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RfecmdinVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RfecmdinVal> for u8 {
    #[inline(always)]
    fn from(variant: RfecmdinVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RfecmdinVal {
    type Ux = u8;
}
impl crate::IsEnum for RfecmdinVal {}
#[doc = "Field `RFECMDIN_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdinValR = crate::FieldReader<RfecmdinVal>;
impl RfecmdinValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RfecmdinVal> {
        match self.bits {
            15 => Some(RfecmdinVal::Allones),
            0 => Some(RfecmdinVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RfecmdinVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RfecmdinVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmdout_val(&self) -> RfecmdoutValR {
        RfecmdoutValR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmdin_val(&self) -> RfecmdinValR {
        RfecmdinValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfecmdout_val(&mut self) -> RfecmdoutValW<RfecmdinRfecmdoutSpec> {
        RfecmdoutValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdin_rfecmdout::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdin_rfecmdout::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfecmdinRfecmdoutSpec;
impl crate::RegisterSpec for RfecmdinRfecmdoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfecmdin_rfecmdout::R`](R) reader structure"]
impl crate::Readable for RfecmdinRfecmdoutSpec {}
#[doc = "`write(|w| ..)` method takes [`rfecmdin_rfecmdout::W`](W) writer structure"]
impl crate::Writable for RfecmdinRfecmdoutSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RFECMDIN_RFECMDOUT to value 0"]
impl crate::Resettable for RfecmdinRfecmdoutSpec {
    const RESET_VALUE: u32 = 0;
}
