#[doc = "Register `MAGNCTL1_MAGNCTL0` reader"]
pub type R = crate::R<Magnctl1Magnctl0Spec>;
#[doc = "Register `MAGNCTL1_MAGNCTL0` writer"]
pub type W = crate::W<Magnctl1Magnctl0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Magnctl0Per {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Magnctl0Per> for u8 {
    #[inline(always)]
    fn from(variant: Magnctl0Per) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Magnctl0Per {
    type Ux = u8;
}
impl crate::IsEnum for Magnctl0Per {}
#[doc = "Field `MAGNCTL0_PER` reader - Internal. Only to be used through TI provided API."]
pub type Magnctl0PerR = crate::FieldReader<Magnctl0Per>;
impl Magnctl0PerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Magnctl0Per> {
        match self.bits {
            255 => Some(Magnctl0Per::Allones),
            0 => Some(Magnctl0Per::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Magnctl0Per::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Magnctl0Per::Allzeros
    }
}
#[doc = "Field `MAGNCTL0_PER` writer - Internal. Only to be used through TI provided API."]
pub type Magnctl0PerW<'a, REG> = crate::FieldWriter<'a, REG, 8, Magnctl0Per>;
impl<'a, REG> Magnctl0PerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Per::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Per::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Magnctl0Scl {
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Div256 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Div128 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Div64 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Div32 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Div16 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Magnctl0Scl> for u8 {
    #[inline(always)]
    fn from(variant: Magnctl0Scl) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Magnctl0Scl {
    type Ux = u8;
}
impl crate::IsEnum for Magnctl0Scl {}
#[doc = "Field `MAGNCTL0_SCL` reader - Internal. Only to be used through TI provided API."]
pub type Magnctl0SclR = crate::FieldReader<Magnctl0Scl>;
impl Magnctl0SclR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Magnctl0Scl> {
        match self.bits {
            8 => Some(Magnctl0Scl::Div256),
            7 => Some(Magnctl0Scl::Div128),
            6 => Some(Magnctl0Scl::Div64),
            5 => Some(Magnctl0Scl::Div32),
            4 => Some(Magnctl0Scl::Div16),
            3 => Some(Magnctl0Scl::Div8),
            2 => Some(Magnctl0Scl::Div4),
            1 => Some(Magnctl0Scl::Div2),
            0 => Some(Magnctl0Scl::Div1),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Magnctl0Scl::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Magnctl0Scl::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Magnctl0Scl::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Magnctl0Scl::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Magnctl0Scl::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div8(&self) -> bool {
        *self == Magnctl0Scl::Div8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Magnctl0Scl::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Magnctl0Scl::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Magnctl0Scl::Div1
    }
}
#[doc = "Field `MAGNCTL0_SCL` writer - Internal. Only to be used through TI provided API."]
pub type Magnctl0SclW<'a, REG> = crate::FieldWriter<'a, REG, 4, Magnctl0Scl>;
impl<'a, REG> Magnctl0SclW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div8(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Scl::Div1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Magnctl0Permode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Periodic = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Oneshot = 0,
}
impl From<Magnctl0Permode> for bool {
    #[inline(always)]
    fn from(variant: Magnctl0Permode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MAGNCTL0_PERMODE` reader - Internal. Only to be used through TI provided API."]
pub type Magnctl0PermodeR = crate::BitReader<Magnctl0Permode>;
impl Magnctl0PermodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Magnctl0Permode {
        match self.bits {
            true => Magnctl0Permode::Periodic,
            false => Magnctl0Permode::Oneshot,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_periodic(&self) -> bool {
        *self == Magnctl0Permode::Periodic
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_oneshot(&self) -> bool {
        *self == Magnctl0Permode::Oneshot
    }
}
#[doc = "Field `MAGNCTL0_PERMODE` writer - Internal. Only to be used through TI provided API."]
pub type Magnctl0PermodeW<'a, REG> = crate::BitWriter<'a, REG, Magnctl0Permode>;
impl<'a, REG> Magnctl0PermodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn periodic(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Permode::Periodic)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn oneshot(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl0Permode::Oneshot)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Magnctl1Per {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Magnctl1Per> for u8 {
    #[inline(always)]
    fn from(variant: Magnctl1Per) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Magnctl1Per {
    type Ux = u8;
}
impl crate::IsEnum for Magnctl1Per {}
#[doc = "Field `MAGNCTL1_PER` reader - Internal. Only to be used through TI provided API."]
pub type Magnctl1PerR = crate::FieldReader<Magnctl1Per>;
impl Magnctl1PerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Magnctl1Per> {
        match self.bits {
            255 => Some(Magnctl1Per::Allones),
            0 => Some(Magnctl1Per::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Magnctl1Per::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Magnctl1Per::Allzeros
    }
}
#[doc = "Field `MAGNCTL1_PER` writer - Internal. Only to be used through TI provided API."]
pub type Magnctl1PerW<'a, REG> = crate::FieldWriter<'a, REG, 8, Magnctl1Per>;
impl<'a, REG> Magnctl1PerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Per::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Per::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Magnctl1Scl {
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Div256 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Div128 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Div64 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Div32 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Div16 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Magnctl1Scl> for u8 {
    #[inline(always)]
    fn from(variant: Magnctl1Scl) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Magnctl1Scl {
    type Ux = u8;
}
impl crate::IsEnum for Magnctl1Scl {}
#[doc = "Field `MAGNCTL1_SCL` reader - Internal. Only to be used through TI provided API."]
pub type Magnctl1SclR = crate::FieldReader<Magnctl1Scl>;
impl Magnctl1SclR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Magnctl1Scl> {
        match self.bits {
            8 => Some(Magnctl1Scl::Div256),
            7 => Some(Magnctl1Scl::Div128),
            6 => Some(Magnctl1Scl::Div64),
            5 => Some(Magnctl1Scl::Div32),
            4 => Some(Magnctl1Scl::Div16),
            3 => Some(Magnctl1Scl::Div8),
            2 => Some(Magnctl1Scl::Div4),
            1 => Some(Magnctl1Scl::Div2),
            0 => Some(Magnctl1Scl::Div1),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Magnctl1Scl::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Magnctl1Scl::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Magnctl1Scl::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Magnctl1Scl::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Magnctl1Scl::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div8(&self) -> bool {
        *self == Magnctl1Scl::Div8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Magnctl1Scl::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Magnctl1Scl::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Magnctl1Scl::Div1
    }
}
#[doc = "Field `MAGNCTL1_SCL` writer - Internal. Only to be used through TI provided API."]
pub type Magnctl1SclW<'a, REG> = crate::FieldWriter<'a, REG, 4, Magnctl1Scl>;
impl<'a, REG> Magnctl1SclW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div8(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Scl::Div1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Magnctl1Permode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Periodic = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Oneshot = 0,
}
impl From<Magnctl1Permode> for bool {
    #[inline(always)]
    fn from(variant: Magnctl1Permode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MAGNCTL1_PERMODE` reader - Internal. Only to be used through TI provided API."]
pub type Magnctl1PermodeR = crate::BitReader<Magnctl1Permode>;
impl Magnctl1PermodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Magnctl1Permode {
        match self.bits {
            true => Magnctl1Permode::Periodic,
            false => Magnctl1Permode::Oneshot,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_periodic(&self) -> bool {
        *self == Magnctl1Permode::Periodic
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_oneshot(&self) -> bool {
        *self == Magnctl1Permode::Oneshot
    }
}
#[doc = "Field `MAGNCTL1_PERMODE` writer - Internal. Only to be used through TI provided API."]
pub type Magnctl1PermodeW<'a, REG> = crate::BitWriter<'a, REG, Magnctl1Permode>;
impl<'a, REG> Magnctl1PermodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn periodic(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Permode::Periodic)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn oneshot(self) -> &'a mut crate::W<REG> {
        self.variant(Magnctl1Permode::Oneshot)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnctl0_per(&self) -> Magnctl0PerR {
        Magnctl0PerR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnctl0_scl(&self) -> Magnctl0SclR {
        Magnctl0SclR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnctl0_permode(&self) -> Magnctl0PermodeR {
        Magnctl0PermodeR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnctl1_per(&self) -> Magnctl1PerR {
        Magnctl1PerR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnctl1_scl(&self) -> Magnctl1SclR {
        Magnctl1SclR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnctl1_permode(&self) -> Magnctl1PermodeR {
        Magnctl1PermodeR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnctl0_per(&mut self) -> Magnctl0PerW<Magnctl1Magnctl0Spec> {
        Magnctl0PerW::new(self, 0)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnctl0_scl(&mut self) -> Magnctl0SclW<Magnctl1Magnctl0Spec> {
        Magnctl0SclW::new(self, 8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnctl0_permode(&mut self) -> Magnctl0PermodeW<Magnctl1Magnctl0Spec> {
        Magnctl0PermodeW::new(self, 12)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnctl1_per(&mut self) -> Magnctl1PerW<Magnctl1Magnctl0Spec> {
        Magnctl1PerW::new(self, 16)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnctl1_scl(&mut self) -> Magnctl1SclW<Magnctl1Magnctl0Spec> {
        Magnctl1SclW::new(self, 24)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnctl1_permode(&mut self) -> Magnctl1PermodeW<Magnctl1Magnctl0Spec> {
        Magnctl1PermodeW::new(self, 28)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnctl1_magnctl0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnctl1_magnctl0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Magnctl1Magnctl0Spec;
impl crate::RegisterSpec for Magnctl1Magnctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`magnctl1_magnctl0::R`](R) reader structure"]
impl crate::Readable for Magnctl1Magnctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`magnctl1_magnctl0::W`](W) writer structure"]
impl crate::Writable for Magnctl1Magnctl0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MAGNCTL1_MAGNCTL0 to value 0"]
impl crate::Resettable for Magnctl1Magnctl0Spec {
    const RESET_VALUE: u32 = 0;
}
