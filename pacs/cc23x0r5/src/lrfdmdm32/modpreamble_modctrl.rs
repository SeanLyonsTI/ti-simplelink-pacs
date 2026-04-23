#[doc = "Register `MODPREAMBLE_MODCTRL` reader"]
pub type R = crate::R<ModpreambleModctrlSpec>;
#[doc = "Register `MODPREAMBLE_MODCTRL` writer"]
pub type W = crate::W<ModpreambleModctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preambleinsert {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Preambleinsert> for bool {
    #[inline(always)]
    fn from(variant: Preambleinsert) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PREAMBLEINSERT` reader - Internal. Only to be used through TI provided API."]
pub type PreambleinsertR = crate::BitReader<Preambleinsert>;
impl PreambleinsertR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Preambleinsert {
        match self.bits {
            true => Preambleinsert::En,
            false => Preambleinsert::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Preambleinsert::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Preambleinsert::Dis
    }
}
#[doc = "Field `PREAMBLEINSERT` writer - Internal. Only to be used through TI provided API."]
pub type PreambleinsertW<'a, REG> = crate::BitWriter<'a, REG, Preambleinsert>;
impl<'a, REG> PreambleinsertW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Preambleinsert::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Preambleinsert::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toneinsert {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Toneinsert> for bool {
    #[inline(always)]
    fn from(variant: Toneinsert) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TONEINSERT` reader - Internal. Only to be used through TI provided API."]
pub type ToneinsertR = crate::BitReader<Toneinsert>;
impl ToneinsertR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Toneinsert {
        match self.bits {
            true => Toneinsert::En,
            false => Toneinsert::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Toneinsert::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Toneinsert::Dis
    }
}
#[doc = "Field `TONEINSERT` writer - Internal. Only to be used through TI provided API."]
pub type ToneinsertW<'a, REG> = crate::BitWriter<'a, REG, Toneinsert>;
impl<'a, REG> ToneinsertW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Toneinsert::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Toneinsert::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fec5terminate {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Fec5terminate> for bool {
    #[inline(always)]
    fn from(variant: Fec5terminate) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FEC5TERMINATE` reader - Internal. Only to be used through TI provided API."]
pub type Fec5terminateR = crate::BitReader<Fec5terminate>;
impl Fec5terminateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fec5terminate {
        match self.bits {
            true => Fec5terminate::On,
            false => Fec5terminate::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Fec5terminate::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Fec5terminate::Off
    }
}
#[doc = "Field `FEC5TERMINATE` writer - Internal. Only to be used through TI provided API."]
pub type Fec5terminateW<'a, REG> = crate::BitWriter<'a, REG, Fec5terminate>;
impl<'a, REG> Fec5terminateW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Fec5terminate::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Fec5terminate::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fecenable {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Fecenable> for bool {
    #[inline(always)]
    fn from(variant: Fecenable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FECENABLE` reader - Internal. Only to be used through TI provided API."]
pub type FecenableR = crate::BitReader<Fecenable>;
impl FecenableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fecenable {
        match self.bits {
            true => Fecenable::On,
            false => Fecenable::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Fecenable::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Fecenable::Off
    }
}
#[doc = "Field `FECENABLE` writer - Internal. Only to be used through TI provided API."]
pub type FecenableW<'a, REG> = crate::BitWriter<'a, REG, Fecenable>;
impl<'a, REG> FecenableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Fecenable::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Fecenable::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Softtxenable {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Softtxenable> for bool {
    #[inline(always)]
    fn from(variant: Softtxenable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFTTXENABLE` reader - Internal. Only to be used through TI provided API."]
pub type SofttxenableR = crate::BitReader<Softtxenable>;
impl SofttxenableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Softtxenable {
        match self.bits {
            true => Softtxenable::On,
            false => Softtxenable::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Softtxenable::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Softtxenable::Off
    }
}
#[doc = "Field `SOFTTXENABLE` writer - Internal. Only to be used through TI provided API."]
pub type SofttxenableW<'a, REG> = crate::BitWriter<'a, REG, Softtxenable>;
impl<'a, REG> SofttxenableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Softtxenable::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Softtxenable::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Softpdiffmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Softpdiffmode> for bool {
    #[inline(always)]
    fn from(variant: Softpdiffmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFTPDIFFMODE` reader - Internal. Only to be used through TI provided API."]
pub type SoftpdiffmodeR = crate::BitReader<Softpdiffmode>;
impl SoftpdiffmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Softpdiffmode {
        match self.bits {
            true => Softpdiffmode::En,
            false => Softpdiffmode::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Softpdiffmode::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Softpdiffmode::Dis
    }
}
#[doc = "Field `SOFTPDIFFMODE` writer - Internal. Only to be used through TI provided API."]
pub type SoftpdiffmodeW<'a, REG> = crate::BitWriter<'a, REG, Softpdiffmode>;
impl<'a, REG> SoftpdiffmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Softpdiffmode::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Softpdiffmode::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bemode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Earlylate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Normal = 0,
}
impl From<C1bemode> for bool {
    #[inline(always)]
    fn from(variant: C1bemode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEMODE` reader - Internal. Only to be used through TI provided API."]
pub type C1bemodeR = crate::BitReader<C1bemode>;
impl C1bemodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bemode {
        match self.bits {
            true => C1bemode::Earlylate,
            false => C1bemode::Normal,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_earlylate(&self) -> bool {
        *self == C1bemode::Earlylate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == C1bemode::Normal
    }
}
#[doc = "Field `C1BEMODE` writer - Internal. Only to be used through TI provided API."]
pub type C1bemodeW<'a, REG> = crate::BitWriter<'a, REG, C1bemode>;
impl<'a, REG> C1bemodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn earlylate(self) -> &'a mut crate::W<REG> {
        self.variant(C1bemode::Earlylate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut crate::W<REG> {
        self.variant(C1bemode::Normal)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stimmode {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Early = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Late = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Normal = 0,
}
impl From<Stimmode> for u8 {
    #[inline(always)]
    fn from(variant: Stimmode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Stimmode {
    type Ux = u8;
}
impl crate::IsEnum for Stimmode {}
#[doc = "Field `STIMMODE` reader - Internal. Only to be used through TI provided API."]
pub type StimmodeR = crate::FieldReader<Stimmode>;
impl StimmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Stimmode> {
        match self.bits {
            2 => Some(Stimmode::Early),
            1 => Some(Stimmode::Late),
            0 => Some(Stimmode::Normal),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_early(&self) -> bool {
        *self == Stimmode::Early
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_late(&self) -> bool {
        *self == Stimmode::Late
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == Stimmode::Normal
    }
}
#[doc = "Field `STIMMODE` writer - Internal. Only to be used through TI provided API."]
pub type StimmodeW<'a, REG> = crate::FieldWriter<'a, REG, 2, Stimmode>;
impl<'a, REG> StimmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn early(self) -> &'a mut crate::W<REG> {
        self.variant(Stimmode::Early)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn late(self) -> &'a mut crate::W<REG> {
        self.variant(Stimmode::Late)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut crate::W<REG> {
        self.variant(Stimmode::Normal)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parbitqualen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Parbitqualen> for bool {
    #[inline(always)]
    fn from(variant: Parbitqualen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PARBITQUALEN` reader - Internal. Only to be used through TI provided API."]
pub type ParbitqualenR = crate::BitReader<Parbitqualen>;
impl ParbitqualenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Parbitqualen {
        match self.bits {
            true => Parbitqualen::On,
            false => Parbitqualen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Parbitqualen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Parbitqualen::Off
    }
}
#[doc = "Field `PARBITQUALEN` writer - Internal. Only to be used through TI provided API."]
pub type ParbitqualenW<'a, REG> = crate::BitWriter<'a, REG, Parbitqualen>;
impl<'a, REG> ParbitqualenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Parbitqualen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Parbitqualen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hdismode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Hdismode> for bool {
    #[inline(always)]
    fn from(variant: Hdismode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HDISMODE` reader - Internal. Only to be used through TI provided API."]
pub type HdismodeR = crate::BitReader<Hdismode>;
impl HdismodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hdismode {
        match self.bits {
            true => Hdismode::En,
            false => Hdismode::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Hdismode::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Hdismode::Dis
    }
}
#[doc = "Field `HDISMODE` writer - Internal. Only to be used through TI provided API."]
pub type HdismodeW<'a, REG> = crate::BitWriter<'a, REG, Hdismode>;
impl<'a, REG> HdismodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Hdismode::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Hdismode::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dsbusel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Dsbusel> for bool {
    #[inline(always)]
    fn from(variant: Dsbusel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DSBUSEL` reader - Internal. Only to be used through TI provided API."]
pub type DsbuselR = crate::BitReader<Dsbusel>;
impl DsbuselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dsbusel {
        match self.bits {
            true => Dsbusel::One,
            false => Dsbusel::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dsbusel::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dsbusel::Zero
    }
}
#[doc = "Field `DSBUSEL` writer - Internal. Only to be used through TI provided API."]
pub type DsbuselW<'a, REG> = crate::BitWriter<'a, REG, Dsbusel>;
impl<'a, REG> DsbuselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbusel::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbusel::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Word {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Word> for u16 {
    #[inline(always)]
    fn from(variant: Word) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Word {
    type Ux = u16;
}
impl crate::IsEnum for Word {}
#[doc = "Field `WORD` reader - Internal. Only to be used through TI provided API."]
pub type WordR = crate::FieldReader<Word>;
impl WordR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Word> {
        match self.bits {
            65535 => Some(Word::Allones),
            0 => Some(Word::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Word::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Word::Allzeros
    }
}
#[doc = "Field `WORD` writer - Internal. Only to be used through TI provided API."]
pub type WordW<'a, REG> = crate::FieldWriter<'a, REG, 16, Word>;
impl<'a, REG> WordW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Word::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Word::Allzeros)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn preambleinsert(&self) -> PreambleinsertR {
        PreambleinsertR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn toneinsert(&self) -> ToneinsertR {
        ToneinsertR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fec5terminate(&self) -> Fec5terminateR {
        Fec5terminateR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fecenable(&self) -> FecenableR {
        FecenableR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn softtxenable(&self) -> SofttxenableR {
        SofttxenableR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn softpdiffmode(&self) -> SoftpdiffmodeR {
        SoftpdiffmodeR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bemode(&self) -> C1bemodeR {
        C1bemodeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stimmode(&self) -> StimmodeR {
        StimmodeR::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn parbitqualen(&self) -> ParbitqualenR {
        ParbitqualenR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hdismode(&self) -> HdismodeR {
        HdismodeR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsbusel(&self) -> DsbuselR {
        DsbuselR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn word(&self) -> WordR {
        WordR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn preambleinsert(&mut self) -> PreambleinsertW<ModpreambleModctrlSpec> {
        PreambleinsertW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn toneinsert(&mut self) -> ToneinsertW<ModpreambleModctrlSpec> {
        ToneinsertW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fec5terminate(&mut self) -> Fec5terminateW<ModpreambleModctrlSpec> {
        Fec5terminateW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fecenable(&mut self) -> FecenableW<ModpreambleModctrlSpec> {
        FecenableW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn softtxenable(&mut self) -> SofttxenableW<ModpreambleModctrlSpec> {
        SofttxenableW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn softpdiffmode(&mut self) -> SoftpdiffmodeW<ModpreambleModctrlSpec> {
        SoftpdiffmodeW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bemode(&mut self) -> C1bemodeW<ModpreambleModctrlSpec> {
        C1bemodeW::new(self, 6)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stimmode(&mut self) -> StimmodeW<ModpreambleModctrlSpec> {
        StimmodeW::new(self, 7)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn parbitqualen(&mut self) -> ParbitqualenW<ModpreambleModctrlSpec> {
        ParbitqualenW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hdismode(&mut self) -> HdismodeW<ModpreambleModctrlSpec> {
        HdismodeW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbusel(&mut self) -> DsbuselW<ModpreambleModctrlSpec> {
        DsbuselW::new(self, 11)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn word(&mut self) -> WordW<ModpreambleModctrlSpec> {
        WordW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modpreamble_modctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modpreamble_modctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModpreambleModctrlSpec;
impl crate::RegisterSpec for ModpreambleModctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modpreamble_modctrl::R`](R) reader structure"]
impl crate::Readable for ModpreambleModctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`modpreamble_modctrl::W`](W) writer structure"]
impl crate::Writable for ModpreambleModctrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODPREAMBLE_MODCTRL to value 0"]
impl crate::Resettable for ModpreambleModctrlSpec {
    const RESET_VALUE: u32 = 0;
}
