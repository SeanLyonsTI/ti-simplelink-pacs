#[doc = "Register `RSSIOFFSET_MAGNTHR` reader"]
pub type R = crate::R<RssioffsetMagnthrSpec>;
#[doc = "Register `RSSIOFFSET_MAGNTHR` writer"]
pub type W = crate::W<RssioffsetMagnthrSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MagnthrVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<MagnthrVal> for u8 {
    #[inline(always)]
    fn from(variant: MagnthrVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MagnthrVal {
    type Ux = u8;
}
impl crate::IsEnum for MagnthrVal {}
#[doc = "Field `MAGNTHR_VAL` reader - Internal. Only to be used through TI provided API."]
pub type MagnthrValR = crate::FieldReader<MagnthrVal>;
impl MagnthrValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MagnthrVal> {
        match self.bits {
            255 => Some(MagnthrVal::Allones),
            0 => Some(MagnthrVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == MagnthrVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == MagnthrVal::Allzeros
    }
}
#[doc = "Field `MAGNTHR_VAL` writer - Internal. Only to be used through TI provided API."]
pub type MagnthrValW<'a, REG> = crate::FieldWriter<'a, REG, 8, MagnthrVal>;
impl<'a, REG> MagnthrValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(MagnthrVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(MagnthrVal::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RssioffsetVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RssioffsetVal> for u8 {
    #[inline(always)]
    fn from(variant: RssioffsetVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RssioffsetVal {
    type Ux = u8;
}
impl crate::IsEnum for RssioffsetVal {}
#[doc = "Field `RSSIOFFSET_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RssioffsetValR = crate::FieldReader<RssioffsetVal>;
impl RssioffsetValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RssioffsetVal> {
        match self.bits {
            255 => Some(RssioffsetVal::Allones),
            0 => Some(RssioffsetVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RssioffsetVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RssioffsetVal::Allzeros
    }
}
#[doc = "Field `RSSIOFFSET_VAL` writer - Internal. Only to be used through TI provided API."]
pub type RssioffsetValW<'a, REG> = crate::FieldWriter<'a, REG, 8, RssioffsetVal>;
impl<'a, REG> RssioffsetValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(RssioffsetVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(RssioffsetVal::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnthr_val(&self) -> MagnthrValR {
        MagnthrValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rssioffset_val(&self) -> RssioffsetValR {
        RssioffsetValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnthr_val(&mut self) -> MagnthrValW<RssioffsetMagnthrSpec> {
        MagnthrValW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rssioffset_val(&mut self) -> RssioffsetValW<RssioffsetMagnthrSpec> {
        RssioffsetValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssioffset_magnthr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rssioffset_magnthr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RssioffsetMagnthrSpec;
impl crate::RegisterSpec for RssioffsetMagnthrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rssioffset_magnthr::R`](R) reader structure"]
impl crate::Readable for RssioffsetMagnthrSpec {}
#[doc = "`write(|w| ..)` method takes [`rssioffset_magnthr::W`](W) writer structure"]
impl crate::Writable for RssioffsetMagnthrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RSSIOFFSET_MAGNTHR to value 0"]
impl crate::Resettable for RssioffsetMagnthrSpec {
    const RESET_VALUE: u32 = 0;
}
