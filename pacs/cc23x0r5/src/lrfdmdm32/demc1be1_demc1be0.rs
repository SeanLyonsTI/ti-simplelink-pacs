#[doc = "Register `DEMC1BE1_DEMC1BE0` reader"]
pub type R = crate::R<Demc1be1Demc1be0Spec>;
#[doc = "Register `DEMC1BE1_DEMC1BE0` writer"]
pub type W = crate::W<Demc1be1Demc1be0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Copyconf {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Copyconf> for u8 {
    #[inline(always)]
    fn from(variant: Copyconf) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Copyconf {
    type Ux = u8;
}
impl crate::IsEnum for Copyconf {}
#[doc = "Field `COPYCONF` reader - Internal. Only to be used through TI provided API."]
pub type CopyconfR = crate::FieldReader<Copyconf>;
impl CopyconfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Copyconf> {
        match self.bits {
            15 => Some(Copyconf::Allones),
            0 => Some(Copyconf::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Copyconf::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Copyconf::Allzeros
    }
}
#[doc = "Field `COPYCONF` writer - Internal. Only to be used through TI provided API."]
pub type CopyconfW<'a, REG> = crate::FieldWriter<'a, REG, 4, Copyconf>;
impl<'a, REG> CopyconfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Copyconf::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Copyconf::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cascconf {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Parallel = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Serial = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Cascconf> for u8 {
    #[inline(always)]
    fn from(variant: Cascconf) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cascconf {
    type Ux = u8;
}
impl crate::IsEnum for Cascconf {}
#[doc = "Field `CASCCONF` reader - Internal. Only to be used through TI provided API."]
pub type CascconfR = crate::FieldReader<Cascconf>;
impl CascconfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cascconf> {
        match self.bits {
            2 => Some(Cascconf::Parallel),
            1 => Some(Cascconf::Serial),
            0 => Some(Cascconf::Single),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_parallel(&self) -> bool {
        *self == Cascconf::Parallel
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_serial(&self) -> bool {
        *self == Cascconf::Serial
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Cascconf::Single
    }
}
#[doc = "Field `CASCCONF` writer - Internal. Only to be used through TI provided API."]
pub type CascconfW<'a, REG> = crate::FieldWriter<'a, REG, 2, Cascconf>;
impl<'a, REG> CascconfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn parallel(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Parallel)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn serial(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Serial)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Maska {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Maska> for u8 {
    #[inline(always)]
    fn from(variant: Maska) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Maska {
    type Ux = u8;
}
impl crate::IsEnum for Maska {}
#[doc = "Field `MASKA` reader - Internal. Only to be used through TI provided API."]
pub type MaskaR = crate::FieldReader<Maska>;
impl MaskaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Maska> {
        match self.bits {
            31 => Some(Maska::Allones),
            0 => Some(Maska::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Maska::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Maska::Allzeros
    }
}
#[doc = "Field `MASKA` writer - Internal. Only to be used through TI provided API."]
pub type MaskaW<'a, REG> = crate::FieldWriter<'a, REG, 5, Maska>;
impl<'a, REG> MaskaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Maska::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Maska::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Maskb {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Maskb> for u8 {
    #[inline(always)]
    fn from(variant: Maskb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Maskb {
    type Ux = u8;
}
impl crate::IsEnum for Maskb {}
#[doc = "Field `MASKB` reader - Internal. Only to be used through TI provided API."]
pub type MaskbR = crate::FieldReader<Maskb>;
impl MaskbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Maskb> {
        match self.bits {
            31 => Some(Maskb::Allones),
            0 => Some(Maskb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Maskb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Maskb::Allzeros
    }
}
#[doc = "Field `MASKB` writer - Internal. Only to be used through TI provided API."]
pub type MaskbW<'a, REG> = crate::FieldWriter<'a, REG, 5, Maskb>;
impl<'a, REG> MaskbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Maskb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Maskb::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Thresholda {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Thresholda> for u8 {
    #[inline(always)]
    fn from(variant: Thresholda) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Thresholda {
    type Ux = u8;
}
impl crate::IsEnum for Thresholda {}
#[doc = "Field `THRESHOLDA` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdaR = crate::FieldReader<Thresholda>;
impl ThresholdaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Thresholda> {
        match self.bits {
            255 => Some(Thresholda::Allones),
            0 => Some(Thresholda::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Thresholda::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Thresholda::Allzeros
    }
}
#[doc = "Field `THRESHOLDA` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdaW<'a, REG> = crate::FieldWriter<'a, REG, 8, Thresholda>;
impl<'a, REG> ThresholdaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholda::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholda::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Thresholdb {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Thresholdb> for u8 {
    #[inline(always)]
    fn from(variant: Thresholdb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Thresholdb {
    type Ux = u8;
}
impl crate::IsEnum for Thresholdb {}
#[doc = "Field `THRESHOLDB` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdbR = crate::FieldReader<Thresholdb>;
impl ThresholdbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Thresholdb> {
        match self.bits {
            255 => Some(Thresholdb::Allones),
            0 => Some(Thresholdb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Thresholdb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Thresholdb::Allzeros
    }
}
#[doc = "Field `THRESHOLDB` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdbW<'a, REG> = crate::FieldWriter<'a, REG, 8, Thresholdb>;
impl<'a, REG> ThresholdbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholdb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholdb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn copyconf(&self) -> CopyconfR {
        CopyconfR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cascconf(&self) -> CascconfR {
        CascconfR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maska(&self) -> MaskaR {
        MaskaR::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bits 11:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maskb(&self) -> MaskbR {
        MaskbR::new(((self.bits >> 11) & 0x1f) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholda(&self) -> ThresholdaR {
        ThresholdaR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdb(&self) -> ThresholdbR {
        ThresholdbR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn copyconf(&mut self) -> CopyconfW<Demc1be1Demc1be0Spec> {
        CopyconfW::new(self, 0)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cascconf(&mut self) -> CascconfW<Demc1be1Demc1be0Spec> {
        CascconfW::new(self, 4)
    }
    #[doc = "Bits 6:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn maska(&mut self) -> MaskaW<Demc1be1Demc1be0Spec> {
        MaskaW::new(self, 6)
    }
    #[doc = "Bits 11:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn maskb(&mut self) -> MaskbW<Demc1be1Demc1be0Spec> {
        MaskbW::new(self, 11)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn thresholda(&mut self) -> ThresholdaW<Demc1be1Demc1be0Spec> {
        ThresholdaW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn thresholdb(&mut self) -> ThresholdbW<Demc1be1Demc1be0Spec> {
        ThresholdbW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be1_demc1be0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be1_demc1be0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be1Demc1be0Spec;
impl crate::RegisterSpec for Demc1be1Demc1be0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be1_demc1be0::R`](R) reader structure"]
impl crate::Readable for Demc1be1Demc1be0Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be1_demc1be0::W`](W) writer structure"]
impl crate::Writable for Demc1be1Demc1be0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMC1BE1_DEMC1BE0 to value 0"]
impl crate::Resettable for Demc1be1Demc1be0Spec {
    const RESET_VALUE: u32 = 0;
}
