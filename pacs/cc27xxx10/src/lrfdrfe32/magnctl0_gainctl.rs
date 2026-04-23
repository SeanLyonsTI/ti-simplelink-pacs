#[doc = "Register `MAGNCTL0_GAINCTL` reader"]
pub type R = crate::R<Magnctl0GainctlSpec>;
#[doc = "Register `MAGNCTL0_GAINCTL` writer"]
pub type W = crate::W<Magnctl0GainctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bde1dvga {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Gain8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Gain4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gain2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Gain1 = 0,
}
impl From<Bde1dvga> for u8 {
    #[inline(always)]
    fn from(variant: Bde1dvga) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bde1dvga {
    type Ux = u8;
}
impl crate::IsEnum for Bde1dvga {}
#[doc = "Field `BDE1DVGA` reader - Internal. Only to be used through TI provided API."]
pub type Bde1dvgaR = crate::FieldReader<Bde1dvga>;
impl Bde1dvgaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bde1dvga {
        match self.bits {
            3 => Bde1dvga::Gain8,
            2 => Bde1dvga::Gain4,
            1 => Bde1dvga::Gain2,
            0 => Bde1dvga::Gain1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain8(&self) -> bool {
        *self == Bde1dvga::Gain8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain4(&self) -> bool {
        *self == Bde1dvga::Gain4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain2(&self) -> bool {
        *self == Bde1dvga::Gain2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain1(&self) -> bool {
        *self == Bde1dvga::Gain1
    }
}
#[doc = "Field `BDE1DVGA` writer - Internal. Only to be used through TI provided API."]
pub type Bde1dvgaW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bde1dvga, crate::Safe>;
impl<'a, REG> Bde1dvgaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain8(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain4(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bde2dvga {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Gain8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Gain4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gain2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Gain1 = 0,
}
impl From<Bde2dvga> for u8 {
    #[inline(always)]
    fn from(variant: Bde2dvga) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bde2dvga {
    type Ux = u8;
}
impl crate::IsEnum for Bde2dvga {}
#[doc = "Field `BDE2DVGA` reader - Internal. Only to be used through TI provided API."]
pub type Bde2dvgaR = crate::FieldReader<Bde2dvga>;
impl Bde2dvgaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bde2dvga {
        match self.bits {
            3 => Bde2dvga::Gain8,
            2 => Bde2dvga::Gain4,
            1 => Bde2dvga::Gain2,
            0 => Bde2dvga::Gain1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain8(&self) -> bool {
        *self == Bde2dvga::Gain8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain4(&self) -> bool {
        *self == Bde2dvga::Gain4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain2(&self) -> bool {
        *self == Bde2dvga::Gain2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain1(&self) -> bool {
        *self == Bde2dvga::Gain1
    }
}
#[doc = "Field `BDE2DVGA` writer - Internal. Only to be used through TI provided API."]
pub type Bde2dvgaW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bde2dvga, crate::Safe>;
impl<'a, REG> Bde2dvgaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain8(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain4(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain1)
    }
}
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
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1dvga(&self) -> Bde1dvgaR {
        Bde1dvgaR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde2dvga(&self) -> Bde2dvgaR {
        Bde2dvgaR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn per(&self) -> PerR {
        PerR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn scl(&self) -> SclR {
        SclR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn permode(&self) -> PermodeR {
        PermodeR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde1dvga(&mut self) -> Bde1dvgaW<Magnctl0GainctlSpec> {
        Bde1dvgaW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde2dvga(&mut self) -> Bde2dvgaW<Magnctl0GainctlSpec> {
        Bde2dvgaW::new(self, 2)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn per(&mut self) -> PerW<Magnctl0GainctlSpec> {
        PerW::new(self, 16)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn scl(&mut self) -> SclW<Magnctl0GainctlSpec> {
        SclW::new(self, 24)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn permode(&mut self) -> PermodeW<Magnctl0GainctlSpec> {
        PermodeW::new(self, 28)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnctl0_gainctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnctl0_gainctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Magnctl0GainctlSpec;
impl crate::RegisterSpec for Magnctl0GainctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`magnctl0_gainctl::R`](R) reader structure"]
impl crate::Readable for Magnctl0GainctlSpec {}
#[doc = "`write(|w| ..)` method takes [`magnctl0_gainctl::W`](W) writer structure"]
impl crate::Writable for Magnctl0GainctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MAGNCTL0_GAINCTL to value 0"]
impl crate::Resettable for Magnctl0GainctlSpec {
    const RESET_VALUE: u32 = 0;
}
