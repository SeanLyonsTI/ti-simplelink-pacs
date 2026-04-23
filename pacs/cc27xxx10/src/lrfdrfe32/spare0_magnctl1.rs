#[doc = "Register `SPARE0_MAGNCTL1` reader"]
pub type R = crate::R<Spare0Magnctl1Spec>;
#[doc = "Register `SPARE0_MAGNCTL1` writer"]
pub type W = crate::W<Spare0Magnctl1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Per {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Per> for u8 {
    #[inline(always)]
    fn from(variant: Per) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Per {
    type Ux = u8;
}
impl crate::IsEnum for Per {}
#[doc = "Field `PER` reader - Internal. Only to be used through TI provided API."]
pub type PerR = crate::FieldReader<Per>;
impl PerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Per> {
        match self.bits {
            255 => Some(Per::Allones),
            0 => Some(Per::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Per::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Per::Allzeros
    }
}
#[doc = "Field `PER` writer - Internal. Only to be used through TI provided API."]
pub type PerW<'a, REG> = crate::FieldWriter<'a, REG, 8, Per>;
impl<'a, REG> PerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Per::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Per::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Scl {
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
impl From<Scl> for u8 {
    #[inline(always)]
    fn from(variant: Scl) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Scl {
    type Ux = u8;
}
impl crate::IsEnum for Scl {}
#[doc = "Field `SCL` reader - Internal. Only to be used through TI provided API."]
pub type SclR = crate::FieldReader<Scl>;
impl SclR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Scl> {
        match self.bits {
            8 => Some(Scl::Div256),
            7 => Some(Scl::Div128),
            6 => Some(Scl::Div64),
            5 => Some(Scl::Div32),
            4 => Some(Scl::Div16),
            3 => Some(Scl::Div8),
            2 => Some(Scl::Div4),
            1 => Some(Scl::Div2),
            0 => Some(Scl::Div1),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Scl::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Scl::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Scl::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Scl::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Scl::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div8(&self) -> bool {
        *self == Scl::Div8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Scl::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Scl::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Scl::Div1
    }
}
#[doc = "Field `SCL` writer - Internal. Only to be used through TI provided API."]
pub type SclW<'a, REG> = crate::FieldWriter<'a, REG, 4, Scl>;
impl<'a, REG> SclW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div8(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Scl::Div1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Periodic = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Oneshot = 0,
}
impl From<Permode> for bool {
    #[inline(always)]
    fn from(variant: Permode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PERMODE` reader - Internal. Only to be used through TI provided API."]
pub type PermodeR = crate::BitReader<Permode>;
impl PermodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Permode {
        match self.bits {
            true => Permode::Periodic,
            false => Permode::Oneshot,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_periodic(&self) -> bool {
        *self == Permode::Periodic
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_oneshot(&self) -> bool {
        *self == Permode::Oneshot
    }
}
#[doc = "Field `PERMODE` writer - Internal. Only to be used through TI provided API."]
pub type PermodeW<'a, REG> = crate::BitWriter<'a, REG, Permode>;
impl<'a, REG> PermodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn periodic(self) -> &'a mut crate::W<REG> {
        self.variant(Permode::Periodic)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn oneshot(self) -> &'a mut crate::W<REG> {
        self.variant(Permode::Oneshot)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn per(&self) -> PerR {
        PerR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn scl(&self) -> SclR {
        SclR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn permode(&self) -> PermodeR {
        PermodeR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn per(&mut self) -> PerW<Spare0Magnctl1Spec> {
        PerW::new(self, 0)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn scl(&mut self) -> SclW<Spare0Magnctl1Spec> {
        SclW::new(self, 8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn permode(&mut self) -> PermodeW<Spare0Magnctl1Spec> {
        PermodeW::new(self, 12)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Spare0Magnctl1Spec> {
        ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare0_magnctl1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare0_magnctl1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Spare0Magnctl1Spec;
impl crate::RegisterSpec for Spare0Magnctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spare0_magnctl1::R`](R) reader structure"]
impl crate::Readable for Spare0Magnctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`spare0_magnctl1::W`](W) writer structure"]
impl crate::Writable for Spare0Magnctl1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SPARE0_MAGNCTL1 to value 0"]
impl crate::Resettable for Spare0Magnctl1Spec {
    const RESET_VALUE: u32 = 0;
}
