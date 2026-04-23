#[doc = "Register `MOD1_MOD0` reader"]
pub type R = crate::R<Mod1Mod0Spec>;
#[doc = "Register `MOD1_MOD0` writer"]
pub type W = crate::W<Mod1Mod0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Intpfact {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Illegal1 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    IntpBy32 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    IntpBy16 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Illegal0 = 0,
}
impl From<Intpfact> for u8 {
    #[inline(always)]
    fn from(variant: Intpfact) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Intpfact {
    type Ux = u8;
}
impl crate::IsEnum for Intpfact {}
#[doc = "Field `INTPFACT` reader - Internal. Only to be used through TI provided API."]
pub type IntpfactR = crate::FieldReader<Intpfact>;
impl IntpfactR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Intpfact {
        match self.bits {
            3 => Intpfact::Illegal1,
            2 => Intpfact::IntpBy32,
            1 => Intpfact::IntpBy16,
            0 => Intpfact::Illegal0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_illegal1(&self) -> bool {
        *self == Intpfact::Illegal1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_intp_by_32(&self) -> bool {
        *self == Intpfact::IntpBy32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_intp_by_16(&self) -> bool {
        *self == Intpfact::IntpBy16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_illegal0(&self) -> bool {
        *self == Intpfact::Illegal0
    }
}
#[doc = "Field `INTPFACT` writer - Internal. Only to be used through TI provided API."]
pub type IntpfactW<'a, REG> = crate::FieldWriter<'a, REG, 2, Intpfact, crate::Safe>;
impl<'a, REG> IntpfactW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn illegal1(self) -> &'a mut crate::W<REG> {
        self.variant(Intpfact::Illegal1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn intp_by_32(self) -> &'a mut crate::W<REG> {
        self.variant(Intpfact::IntpBy32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn intp_by_16(self) -> &'a mut crate::W<REG> {
        self.variant(Intpfact::IntpBy16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn illegal0(self) -> &'a mut crate::W<REG> {
        self.variant(Intpfact::Illegal0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shpgain {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    X8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    X4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    X2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    X1 = 0,
}
impl From<Shpgain> for u8 {
    #[inline(always)]
    fn from(variant: Shpgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shpgain {
    type Ux = u8;
}
impl crate::IsEnum for Shpgain {}
#[doc = "Field `SHPGAIN` reader - Internal. Only to be used through TI provided API."]
pub type ShpgainR = crate::FieldReader<Shpgain>;
impl ShpgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Shpgain {
        match self.bits {
            3 => Shpgain::X8,
            2 => Shpgain::X4,
            1 => Shpgain::X2,
            0 => Shpgain::X1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_x8(&self) -> bool {
        *self == Shpgain::X8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_x4(&self) -> bool {
        *self == Shpgain::X4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_x2(&self) -> bool {
        *self == Shpgain::X2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_x1(&self) -> bool {
        *self == Shpgain::X1
    }
}
#[doc = "Field `SHPGAIN` writer - Internal. Only to be used through TI provided API."]
pub type ShpgainW<'a, REG> = crate::FieldWriter<'a, REG, 2, Shpgain, crate::Safe>;
impl<'a, REG> ShpgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn x8(self) -> &'a mut crate::W<REG> {
        self.variant(Shpgain::X8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn x4(self) -> &'a mut crate::W<REG> {
        self.variant(Shpgain::X4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn x2(self) -> &'a mut crate::W<REG> {
        self.variant(Shpgain::X2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn x1(self) -> &'a mut crate::W<REG> {
        self.variant(Shpgain::X1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Canpthgain {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    TwoPowM18 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    TwoPowM17 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    TwoPowM16 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    TwoPowM15 = 0,
}
impl From<Canpthgain> for u8 {
    #[inline(always)]
    fn from(variant: Canpthgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Canpthgain {
    type Ux = u8;
}
impl crate::IsEnum for Canpthgain {}
#[doc = "Field `CANPTHGAIN` reader - Internal. Only to be used through TI provided API."]
pub type CanpthgainR = crate::FieldReader<Canpthgain>;
impl CanpthgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Canpthgain {
        match self.bits {
            3 => Canpthgain::TwoPowM18,
            2 => Canpthgain::TwoPowM17,
            1 => Canpthgain::TwoPowM16,
            0 => Canpthgain::TwoPowM15,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two_pow_m_18(&self) -> bool {
        *self == Canpthgain::TwoPowM18
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two_pow_m_17(&self) -> bool {
        *self == Canpthgain::TwoPowM17
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two_pow_m_16(&self) -> bool {
        *self == Canpthgain::TwoPowM16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two_pow_m_15(&self) -> bool {
        *self == Canpthgain::TwoPowM15
    }
}
#[doc = "Field `CANPTHGAIN` writer - Internal. Only to be used through TI provided API."]
pub type CanpthgainW<'a, REG> = crate::FieldWriter<'a, REG, 2, Canpthgain, crate::Safe>;
impl<'a, REG> CanpthgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two_pow_m_18(self) -> &'a mut crate::W<REG> {
        self.variant(Canpthgain::TwoPowM18)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two_pow_m_17(self) -> &'a mut crate::W<REG> {
        self.variant(Canpthgain::TwoPowM17)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two_pow_m_16(self) -> &'a mut crate::W<REG> {
        self.variant(Canpthgain::TwoPowM16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two_pow_m_15(self) -> &'a mut crate::W<REG> {
        self.variant(Canpthgain::TwoPowM15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Symshp {
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Chirp = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Shapedzigbee = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pcwspsk = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Zigbee = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Shapedfsk = 0,
}
impl From<Symshp> for u8 {
    #[inline(always)]
    fn from(variant: Symshp) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Symshp {
    type Ux = u8;
}
impl crate::IsEnum for Symshp {}
#[doc = "Field `SYMSHP` reader - Internal. Only to be used through TI provided API."]
pub type SymshpR = crate::FieldReader<Symshp>;
impl SymshpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Symshp> {
        match self.bits {
            4 => Some(Symshp::Chirp),
            3 => Some(Symshp::Shapedzigbee),
            2 => Some(Symshp::Pcwspsk),
            1 => Some(Symshp::Zigbee),
            0 => Some(Symshp::Shapedfsk),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_chirp(&self) -> bool {
        *self == Symshp::Chirp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_shapedzigbee(&self) -> bool {
        *self == Symshp::Shapedzigbee
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pcwspsk(&self) -> bool {
        *self == Symshp::Pcwspsk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zigbee(&self) -> bool {
        *self == Symshp::Zigbee
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_shapedfsk(&self) -> bool {
        *self == Symshp::Shapedfsk
    }
}
#[doc = "Field `SYMSHP` writer - Internal. Only to be used through TI provided API."]
pub type SymshpW<'a, REG> = crate::FieldWriter<'a, REG, 3, Symshp>;
impl<'a, REG> SymshpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chirp(self) -> &'a mut crate::W<REG> {
        self.variant(Symshp::Chirp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shapedzigbee(self) -> &'a mut crate::W<REG> {
        self.variant(Symshp::Shapedzigbee)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pcwspsk(self) -> &'a mut crate::W<REG> {
        self.variant(Symshp::Pcwspsk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zigbee(self) -> &'a mut crate::W<REG> {
        self.variant(Symshp::Zigbee)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shapedfsk(self) -> &'a mut crate::W<REG> {
        self.variant(Symshp::Shapedfsk)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Scheme {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    TwoPointModFrf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    InloopModFrf = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    InloopModFref = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nc = 0,
}
impl From<Scheme> for u8 {
    #[inline(always)]
    fn from(variant: Scheme) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Scheme {
    type Ux = u8;
}
impl crate::IsEnum for Scheme {}
#[doc = "Field `SCHEME` reader - Internal. Only to be used through TI provided API."]
pub type SchemeR = crate::FieldReader<Scheme>;
impl SchemeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Scheme {
        match self.bits {
            3 => Scheme::TwoPointModFrf,
            2 => Scheme::InloopModFrf,
            1 => Scheme::InloopModFref,
            0 => Scheme::Nc,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two_point_mod_frf(&self) -> bool {
        *self == Scheme::TwoPointModFrf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_inloop_mod_frf(&self) -> bool {
        *self == Scheme::InloopModFrf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_inloop_mod_fref(&self) -> bool {
        *self == Scheme::InloopModFref
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nc(&self) -> bool {
        *self == Scheme::Nc
    }
}
#[doc = "Field `SCHEME` writer - Internal. Only to be used through TI provided API."]
pub type SchemeW<'a, REG> = crate::FieldWriter<'a, REG, 2, Scheme, crate::Safe>;
impl<'a, REG> SchemeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two_point_mod_frf(self) -> &'a mut crate::W<REG> {
        self.variant(Scheme::TwoPointModFrf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn inloop_mod_frf(self) -> &'a mut crate::W<REG> {
        self.variant(Scheme::InloopModFrf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn inloop_mod_fref(self) -> &'a mut crate::W<REG> {
        self.variant(Scheme::InloopModFref)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nc(self) -> &'a mut crate::W<REG> {
        self.variant(Scheme::Nc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Foff {
    #[doc = "4095: Internal. Only to be used through TI provided API."]
    Allones = 4095,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Foff> for u16 {
    #[inline(always)]
    fn from(variant: Foff) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Foff {
    type Ux = u16;
}
impl crate::IsEnum for Foff {}
#[doc = "Field `FOFF` reader - Internal. Only to be used through TI provided API."]
pub type FoffR = crate::FieldReader<Foff>;
impl FoffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Foff> {
        match self.bits {
            4095 => Some(Foff::Allones),
            0 => Some(Foff::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Foff::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Foff::Allzeros
    }
}
#[doc = "Field `FOFF` writer - Internal. Only to be used through TI provided API."]
pub type FoffW<'a, REG> = crate::FieldWriter<'a, REG, 12, Foff>;
impl<'a, REG> FoffW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Foff::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Foff::Allzeros)
    }
}
impl R {
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn intpfact(&self) -> IntpfactR {
        IntpfactR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shpgain(&self) -> ShpgainR {
        ShpgainR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn canpthgain(&self) -> CanpthgainR {
        CanpthgainR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn symshp(&self) -> SymshpR {
        SymshpR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn scheme(&self) -> SchemeR {
        SchemeR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 16:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn foff(&self) -> FoffR {
        FoffR::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn intpfact(&mut self) -> IntpfactW<Mod1Mod0Spec> {
        IntpfactW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shpgain(&mut self) -> ShpgainW<Mod1Mod0Spec> {
        ShpgainW::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn canpthgain(&mut self) -> CanpthgainW<Mod1Mod0Spec> {
        CanpthgainW::new(self, 6)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn symshp(&mut self) -> SymshpW<Mod1Mod0Spec> {
        SymshpW::new(self, 8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn scheme(&mut self) -> SchemeW<Mod1Mod0Spec> {
        SchemeW::new(self, 11)
    }
    #[doc = "Bits 16:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn foff(&mut self) -> FoffW<Mod1Mod0Spec> {
        FoffW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mod1_mod0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mod1_mod0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mod1Mod0Spec;
impl crate::RegisterSpec for Mod1Mod0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mod1_mod0::R`](R) reader structure"]
impl crate::Readable for Mod1Mod0Spec {}
#[doc = "`write(|w| ..)` method takes [`mod1_mod0::W`](W) writer structure"]
impl crate::Writable for Mod1Mod0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MOD1_MOD0 to value 0"]
impl crate::Resettable for Mod1Mod0Spec {
    const RESET_VALUE: u32 = 0;
}
