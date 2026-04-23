#[doc = "Register `DEMDEBUG_DEMSOFTPDIFF` reader"]
pub type R = crate::R<DemdebugDemsoftpdiffSpec>;
#[doc = "Register `DEMDEBUG_DEMSOFTPDIFF` writer"]
pub type W = crate::W<DemdebugDemsoftpdiffSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u8 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u8;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            255 => Some(Val::Allones),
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
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 8, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loopbackmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Loopbackmode> for bool {
    #[inline(always)]
    fn from(variant: Loopbackmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOOPBACKMODE` reader - Internal. Only to be used through TI provided API."]
pub type LoopbackmodeR = crate::BitReader<Loopbackmode>;
impl LoopbackmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Loopbackmode {
        match self.bits {
            true => Loopbackmode::One,
            false => Loopbackmode::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Loopbackmode::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Loopbackmode::Zero
    }
}
#[doc = "Field `LOOPBACKMODE` writer - Internal. Only to be used through TI provided API."]
pub type LoopbackmodeW<'a, REG> = crate::BitWriter<'a, REG, Loopbackmode>;
impl<'a, REG> LoopbackmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackmode::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackmode::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Frontenddebug {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Fidc = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Frac = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Chfi = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Bde2 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fexb2 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Iqmc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nosel = 0,
}
impl From<Frontenddebug> for u8 {
    #[inline(always)]
    fn from(variant: Frontenddebug) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Frontenddebug {
    type Ux = u8;
}
impl crate::IsEnum for Frontenddebug {}
#[doc = "Field `FRONTENDDEBUG` reader - Internal. Only to be used through TI provided API."]
pub type FrontenddebugR = crate::FieldReader<Frontenddebug>;
impl FrontenddebugR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Frontenddebug {
        match self.bits {
            7 => Frontenddebug::Fidc,
            6 => Frontenddebug::Frac,
            5 => Frontenddebug::Chfi,
            4 => Frontenddebug::Bde2,
            3 => Frontenddebug::Fexb2,
            2 => Frontenddebug::Bde1,
            1 => Frontenddebug::Iqmc,
            0 => Frontenddebug::Nosel,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fidc(&self) -> bool {
        *self == Frontenddebug::Fidc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_frac(&self) -> bool {
        *self == Frontenddebug::Frac
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_chfi(&self) -> bool {
        *self == Frontenddebug::Chfi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde2(&self) -> bool {
        *self == Frontenddebug::Bde2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fexb2(&self) -> bool {
        *self == Frontenddebug::Fexb2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Frontenddebug::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iqmc(&self) -> bool {
        *self == Frontenddebug::Iqmc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nosel(&self) -> bool {
        *self == Frontenddebug::Nosel
    }
}
#[doc = "Field `FRONTENDDEBUG` writer - Internal. Only to be used through TI provided API."]
pub type FrontenddebugW<'a, REG> = crate::FieldWriter<'a, REG, 3, Frontenddebug, crate::Safe>;
impl<'a, REG> FrontenddebugW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fidc(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Fidc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frac(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Frac)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chfi(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Chfi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde2(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Bde2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fexb2(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Fexb2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iqmc(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Iqmc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nosel(self) -> &'a mut crate::W<REG> {
        self.variant(Frontenddebug::Nosel)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frontendtrigger {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Frontendtrigger> for bool {
    #[inline(always)]
    fn from(variant: Frontendtrigger) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FRONTENDTRIGGER` reader - Internal. Only to be used through TI provided API."]
pub type FrontendtriggerR = crate::BitReader<Frontendtrigger>;
impl FrontendtriggerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Frontendtrigger {
        match self.bits {
            true => Frontendtrigger::One,
            false => Frontendtrigger::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Frontendtrigger::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Frontendtrigger::Zero
    }
}
#[doc = "Field `FRONTENDTRIGGER` writer - Internal. Only to be used through TI provided API."]
pub type FrontendtriggerW<'a, REG> = crate::BitWriter<'a, REG, Frontendtrigger>;
impl<'a, REG> FrontendtriggerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Frontendtrigger::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Frontendtrigger::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Decstagedebug {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Sofd = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Stim = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Mafc = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    C1be = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Mafi = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Fife = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Pdif = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nosel = 0,
}
impl From<Decstagedebug> for u8 {
    #[inline(always)]
    fn from(variant: Decstagedebug) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Decstagedebug {
    type Ux = u8;
}
impl crate::IsEnum for Decstagedebug {}
#[doc = "Field `DECSTAGEDEBUG` reader - Internal. Only to be used through TI provided API."]
pub type DecstagedebugR = crate::FieldReader<Decstagedebug>;
impl DecstagedebugR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Decstagedebug {
        match self.bits {
            7 => Decstagedebug::Sofd,
            6 => Decstagedebug::Stim,
            5 => Decstagedebug::Mafc,
            4 => Decstagedebug::C1be,
            3 => Decstagedebug::Mafi,
            2 => Decstagedebug::Fife,
            1 => Decstagedebug::Pdif,
            0 => Decstagedebug::Nosel,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sofd(&self) -> bool {
        *self == Decstagedebug::Sofd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Decstagedebug::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Decstagedebug::Mafc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_c1be(&self) -> bool {
        *self == Decstagedebug::C1be
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == Decstagedebug::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == Decstagedebug::Fife
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif(&self) -> bool {
        *self == Decstagedebug::Pdif
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nosel(&self) -> bool {
        *self == Decstagedebug::Nosel
    }
}
#[doc = "Field `DECSTAGEDEBUG` writer - Internal. Only to be used through TI provided API."]
pub type DecstagedebugW<'a, REG> = crate::FieldWriter<'a, REG, 3, Decstagedebug, crate::Safe>;
impl<'a, REG> DecstagedebugW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sofd(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Sofd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Mafc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1be(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::C1be)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Fife)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Pdif)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nosel(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagedebug::Nosel)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decstagetrigger {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Decstagetrigger> for bool {
    #[inline(always)]
    fn from(variant: Decstagetrigger) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DECSTAGETRIGGER` reader - Internal. Only to be used through TI provided API."]
pub type DecstagetriggerR = crate::BitReader<Decstagetrigger>;
impl DecstagetriggerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Decstagetrigger {
        match self.bits {
            true => Decstagetrigger::One,
            false => Decstagetrigger::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Decstagetrigger::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Decstagetrigger::Zero
    }
}
#[doc = "Field `DECSTAGETRIGGER` writer - Internal. Only to be used through TI provided API."]
pub type DecstagetriggerW<'a, REG> = crate::BitWriter<'a, REG, Decstagetrigger>;
impl<'a, REG> DecstagetriggerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagetrigger::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Decstagetrigger::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Loopbackpin {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Gpi7 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Gpi6 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Gpi5 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Gpi4 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Gpi3 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Gpi2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gpi1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Gpi0 = 0,
}
impl From<Loopbackpin> for u8 {
    #[inline(always)]
    fn from(variant: Loopbackpin) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Loopbackpin {
    type Ux = u8;
}
impl crate::IsEnum for Loopbackpin {}
#[doc = "Field `LOOPBACKPIN` reader - Internal. Only to be used through TI provided API."]
pub type LoopbackpinR = crate::FieldReader<Loopbackpin>;
impl LoopbackpinR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Loopbackpin {
        match self.bits {
            7 => Loopbackpin::Gpi7,
            6 => Loopbackpin::Gpi6,
            5 => Loopbackpin::Gpi5,
            4 => Loopbackpin::Gpi4,
            3 => Loopbackpin::Gpi3,
            2 => Loopbackpin::Gpi2,
            1 => Loopbackpin::Gpi1,
            0 => Loopbackpin::Gpi0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi7(&self) -> bool {
        *self == Loopbackpin::Gpi7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi6(&self) -> bool {
        *self == Loopbackpin::Gpi6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi5(&self) -> bool {
        *self == Loopbackpin::Gpi5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi4(&self) -> bool {
        *self == Loopbackpin::Gpi4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi3(&self) -> bool {
        *self == Loopbackpin::Gpi3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi2(&self) -> bool {
        *self == Loopbackpin::Gpi2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi1(&self) -> bool {
        *self == Loopbackpin::Gpi1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi0(&self) -> bool {
        *self == Loopbackpin::Gpi0
    }
}
#[doc = "Field `LOOPBACKPIN` writer - Internal. Only to be used through TI provided API."]
pub type LoopbackpinW<'a, REG> = crate::FieldWriter<'a, REG, 3, Loopbackpin, crate::Safe>;
impl<'a, REG> LoopbackpinW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi7(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi6(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi5(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi4(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi3(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi2(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi1(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi0(self) -> &'a mut crate::W<REG> {
        self.variant(Loopbackpin::Gpi0)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loopbackmode(&self) -> LoopbackmodeR {
        LoopbackmodeR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frontenddebug(&self) -> FrontenddebugR {
        FrontenddebugR::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frontendtrigger(&self) -> FrontendtriggerR {
        FrontendtriggerR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn decstagedebug(&self) -> DecstagedebugR {
        DecstagedebugR::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn decstagetrigger(&self) -> DecstagetriggerR {
        DecstagetriggerR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loopbackpin(&self) -> LoopbackpinR {
        LoopbackpinR::new(((self.bits >> 25) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<DemdebugDemsoftpdiffSpec> {
        ValW::new(self, 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loopbackmode(&mut self) -> LoopbackmodeW<DemdebugDemsoftpdiffSpec> {
        LoopbackmodeW::new(self, 16)
    }
    #[doc = "Bits 17:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frontenddebug(&mut self) -> FrontenddebugW<DemdebugDemsoftpdiffSpec> {
        FrontenddebugW::new(self, 17)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frontendtrigger(&mut self) -> FrontendtriggerW<DemdebugDemsoftpdiffSpec> {
        FrontendtriggerW::new(self, 20)
    }
    #[doc = "Bits 21:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn decstagedebug(&mut self) -> DecstagedebugW<DemdebugDemsoftpdiffSpec> {
        DecstagedebugW::new(self, 21)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn decstagetrigger(&mut self) -> DecstagetriggerW<DemdebugDemsoftpdiffSpec> {
        DecstagetriggerW::new(self, 24)
    }
    #[doc = "Bits 25:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loopbackpin(&mut self) -> LoopbackpinW<DemdebugDemsoftpdiffSpec> {
        LoopbackpinW::new(self, 25)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdebug_demsoftpdiff::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdebug_demsoftpdiff::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DemdebugDemsoftpdiffSpec;
impl crate::RegisterSpec for DemdebugDemsoftpdiffSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdebug_demsoftpdiff::R`](R) reader structure"]
impl crate::Readable for DemdebugDemsoftpdiffSpec {}
#[doc = "`write(|w| ..)` method takes [`demdebug_demsoftpdiff::W`](W) writer structure"]
impl crate::Writable for DemdebugDemsoftpdiffSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMDEBUG_DEMSOFTPDIFF to value 0"]
impl crate::Resettable for DemdebugDemsoftpdiffSpec {
    const RESET_VALUE: u32 = 0;
}
