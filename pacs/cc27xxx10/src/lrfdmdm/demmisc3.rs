#[doc = "Register `DEMMISC3` reader"]
pub type R = crate::R<Demmisc3Spec>;
#[doc = "Register `DEMMISC3` writer"]
pub type W = crate::W<Demmisc3Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bde2decratio {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Bde2decratio> for u8 {
    #[inline(always)]
    fn from(variant: Bde2decratio) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bde2decratio {
    type Ux = u8;
}
impl crate::IsEnum for Bde2decratio {}
#[doc = "Field `BDE2DECRATIO` reader - Internal. Only to be used through TI provided API."]
pub type Bde2decratioR = crate::FieldReader<Bde2decratio>;
impl Bde2decratioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Bde2decratio> {
        match self.bits {
            3 => Some(Bde2decratio::Div8),
            2 => Some(Bde2decratio::Div4),
            1 => Some(Bde2decratio::Div2),
            0 => Some(Bde2decratio::Div1),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div8(&self) -> bool {
        *self == Bde2decratio::Div8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Bde2decratio::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Bde2decratio::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Bde2decratio::Div1
    }
}
#[doc = "Field `BDE2DECRATIO` writer - Internal. Only to be used through TI provided API."]
pub type Bde2decratioW<'a, REG> = crate::FieldWriter<'a, REG, 5, Bde2decratio>;
impl<'a, REG> Bde2decratioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div8(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2decratio::Div8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2decratio::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2decratio::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2decratio::Div1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pdifdecim {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Pdifdecim> for u8 {
    #[inline(always)]
    fn from(variant: Pdifdecim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pdifdecim {
    type Ux = u8;
}
impl crate::IsEnum for Pdifdecim {}
#[doc = "Field `PDIFDECIM` reader - Internal. Only to be used through TI provided API."]
pub type PdifdecimR = crate::FieldReader<Pdifdecim>;
impl PdifdecimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pdifdecim> {
        match self.bits {
            2 => Some(Pdifdecim::Div4),
            1 => Some(Pdifdecim::Div2),
            0 => Some(Pdifdecim::Div1),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Pdifdecim::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Pdifdecim::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Pdifdecim::Div1
    }
}
#[doc = "Field `PDIFDECIM` writer - Internal. Only to be used through TI provided API."]
pub type PdifdecimW<'a, REG> = crate::FieldWriter<'a, REG, 2, Pdifdecim>;
impl<'a, REG> PdifdecimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifdecim::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifdecim::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifdecim::Div1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bde1numstages {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Bde1numstages> for bool {
    #[inline(always)]
    fn from(variant: Bde1numstages) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BDE1NUMSTAGES` reader - Internal. Only to be used through TI provided API."]
pub type Bde1numstagesR = crate::BitReader<Bde1numstages>;
impl Bde1numstagesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bde1numstages {
        match self.bits {
            true => Bde1numstages::Div2,
            false => Bde1numstages::Div1,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Bde1numstages::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Bde1numstages::Div1
    }
}
#[doc = "Field `BDE1NUMSTAGES` writer - Internal. Only to be used through TI provided API."]
pub type Bde1numstagesW<'a, REG> = crate::BitWriter<'a, REG, Bde1numstages>;
impl<'a, REG> Bde1numstagesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1numstages::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1numstages::Div1)
    }
}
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
pub enum Lqiperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Sym1024 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Sym256 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Sym64 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sym16 = 0,
}
impl From<Lqiperiod> for u8 {
    #[inline(always)]
    fn from(variant: Lqiperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lqiperiod {
    type Ux = u8;
}
impl crate::IsEnum for Lqiperiod {}
#[doc = "Field `LQIPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type LqiperiodR = crate::FieldReader<Lqiperiod>;
impl LqiperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lqiperiod {
        match self.bits {
            3 => Lqiperiod::Sym1024,
            2 => Lqiperiod::Sym256,
            1 => Lqiperiod::Sym64,
            0 => Lqiperiod::Sym16,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym1024(&self) -> bool {
        *self == Lqiperiod::Sym1024
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym256(&self) -> bool {
        *self == Lqiperiod::Sym256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym64(&self) -> bool {
        *self == Lqiperiod::Sym64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym16(&self) -> bool {
        *self == Lqiperiod::Sym16
    }
}
#[doc = "Field `LQIPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type LqiperiodW<'a, REG> = crate::FieldWriter<'a, REG, 2, Lqiperiod, crate::Safe>;
impl<'a, REG> LqiperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym1024(self) -> &'a mut crate::W<REG> {
        self.variant(Lqiperiod::Sym1024)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym256(self) -> &'a mut crate::W<REG> {
        self.variant(Lqiperiod::Sym256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym64(self) -> &'a mut crate::W<REG> {
        self.variant(Lqiperiod::Sym64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym16(self) -> &'a mut crate::W<REG> {
        self.variant(Lqiperiod::Sym16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bde1filtmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div1 = 0,
}
impl From<Bde1filtmode> for bool {
    #[inline(always)]
    fn from(variant: Bde1filtmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BDE1FILTMODE` reader - Internal. Only to be used through TI provided API."]
pub type Bde1filtmodeR = crate::BitReader<Bde1filtmode>;
impl Bde1filtmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bde1filtmode {
        match self.bits {
            true => Bde1filtmode::Div2,
            false => Bde1filtmode::Div1,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Bde1filtmode::Div2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1(&self) -> bool {
        *self == Bde1filtmode::Div1
    }
}
#[doc = "Field `BDE1FILTMODE` writer - Internal. Only to be used through TI provided API."]
pub type Bde1filtmodeW<'a, REG> = crate::BitWriter<'a, REG, Bde1filtmode>;
impl<'a, REG> Bde1filtmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1filtmode::Div2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1filtmode::Div1)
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
#[doc = "Field `CDCOVERRIDE` reader - Internal. Only to be used through TI provided API."]
pub type CdcoverrideR = crate::BitReader;
#[doc = "Field `CDCOVERRIDE` writer - Internal. Only to be used through TI provided API."]
pub type CdcoverrideW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde2decratio(&self) -> Bde2decratioR {
        Bde2decratioR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdifdecim(&self) -> PdifdecimR {
        PdifdecimR::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1numstages(&self) -> Bde1numstagesR {
        Bde1numstagesR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1dvga(&self) -> Bde1dvgaR {
        Bde1dvgaR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lqiperiod(&self) -> LqiperiodR {
        LqiperiodR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1filtmode(&self) -> Bde1filtmodeR {
        Bde1filtmodeR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde2dvga(&self) -> Bde2dvgaR {
        Bde2dvgaR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdcoverride(&self) -> CdcoverrideR {
        CdcoverrideR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde2decratio(&mut self) -> Bde2decratioW<Demmisc3Spec> {
        Bde2decratioW::new(self, 0)
    }
    #[doc = "Bits 5:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdifdecim(&mut self) -> PdifdecimW<Demmisc3Spec> {
        PdifdecimW::new(self, 5)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde1numstages(&mut self) -> Bde1numstagesW<Demmisc3Spec> {
        Bde1numstagesW::new(self, 7)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde1dvga(&mut self) -> Bde1dvgaW<Demmisc3Spec> {
        Bde1dvgaW::new(self, 8)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lqiperiod(&mut self) -> LqiperiodW<Demmisc3Spec> {
        LqiperiodW::new(self, 10)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde1filtmode(&mut self) -> Bde1filtmodeW<Demmisc3Spec> {
        Bde1filtmodeW::new(self, 12)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde2dvga(&mut self) -> Bde2dvgaW<Demmisc3Spec> {
        Bde2dvgaW::new(self, 13)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cdcoverride(&mut self) -> CdcoverrideW<Demmisc3Spec> {
        CdcoverrideW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmisc3Spec;
impl crate::RegisterSpec for Demmisc3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmisc3::R`](R) reader structure"]
impl crate::Readable for Demmisc3Spec {}
#[doc = "`write(|w| ..)` method takes [`demmisc3::W`](W) writer structure"]
impl crate::Writable for Demmisc3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMISC3 to value 0"]
impl crate::Resettable for Demmisc3Spec {
    const RESET_VALUE: u32 = 0;
}
