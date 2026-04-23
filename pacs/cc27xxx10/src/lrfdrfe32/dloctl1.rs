#[doc = "Register `DLOCTL1` reader"]
pub type R = crate::R<Dloctl1Spec>;
#[doc = "Register `DLOCTL1` writer"]
pub type W = crate::W<Dloctl1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mtdcrstn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Active = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Reset = 0,
}
impl From<Mtdcrstn> for bool {
    #[inline(always)]
    fn from(variant: Mtdcrstn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MTDCRSTN` reader - Internal. Only to be used through TI provided API."]
pub type MtdcrstnR = crate::BitReader<Mtdcrstn>;
impl MtdcrstnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mtdcrstn {
        match self.bits {
            true => Mtdcrstn::Active,
            false => Mtdcrstn::Reset,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Mtdcrstn::Active
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == Mtdcrstn::Reset
    }
}
#[doc = "Field `MTDCRSTN` writer - Internal. Only to be used through TI provided API."]
pub type MtdcrstnW<'a, REG> = crate::BitWriter<'a, REG, Mtdcrstn>;
impl<'a, REG> MtdcrstnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn active(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdcrstn::Active)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdcrstn::Reset)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modinit {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Activate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Deactivate = 0,
}
impl From<Modinit> for bool {
    #[inline(always)]
    fn from(variant: Modinit) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODINIT` reader - Internal. Only to be used through TI provided API."]
pub type ModinitR = crate::BitReader<Modinit>;
impl ModinitR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Modinit {
        match self.bits {
            true => Modinit::Activate,
            false => Modinit::Deactivate,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_activate(&self) -> bool {
        *self == Modinit::Activate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_deactivate(&self) -> bool {
        *self == Modinit::Deactivate
    }
}
#[doc = "Field `MODINIT` writer - Internal. Only to be used through TI provided API."]
pub type ModinitW<'a, REG> = crate::BitWriter<'a, REG, Modinit>;
impl<'a, REG> ModinitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn activate(self) -> &'a mut crate::W<REG> {
        self.variant(Modinit::Activate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn deactivate(self) -> &'a mut crate::W<REG> {
        self.variant(Modinit::Deactivate)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mod {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mod> for bool {
    #[inline(always)]
    fn from(variant: Mod) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MOD` reader - Internal. Only to be used through TI provided API."]
pub type ModR = crate::BitReader<Mod>;
impl ModR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mod {
        match self.bits {
            true => Mod::En,
            false => Mod::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mod::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mod::Dis
    }
}
#[doc = "Field `MOD` writer - Internal. Only to be used through TI provided API."]
pub type ModW<'a, REG> = crate::BitWriter<'a, REG, Mod>;
impl<'a, REG> ModW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mod::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mod::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iir {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Iir> for bool {
    #[inline(always)]
    fn from(variant: Iir) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IIR` reader - Internal. Only to be used through TI provided API."]
pub type IirR = crate::BitReader<Iir>;
impl IirR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iir {
        match self.bits {
            true => Iir::En,
            false => Iir::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Iir::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Iir::Dis
    }
}
#[doc = "Field `IIR` writer - Internal. Only to be used through TI provided API."]
pub type IirW<'a, REG> = crate::BitWriter<'a, REG, Iir>;
impl<'a, REG> IirW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Iir::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Iir::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pllmon {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pllmon> for bool {
    #[inline(always)]
    fn from(variant: Pllmon) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PLLMON` reader - Internal. Only to be used through TI provided API."]
pub type PllmonR = crate::BitReader<Pllmon>;
impl PllmonR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pllmon {
        match self.bits {
            true => Pllmon::En,
            false => Pllmon::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pllmon::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pllmon::Dis
    }
}
#[doc = "Field `PLLMON` writer - Internal. Only to be used through TI provided API."]
pub type PllmonW<'a, REG> = crate::BitWriter<'a, REG, Pllmon>;
impl<'a, REG> PllmonW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pllmon::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pllmon::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phedisc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Phedisc> for bool {
    #[inline(always)]
    fn from(variant: Phedisc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PHEDISC` reader - Internal. Only to be used through TI provided API."]
pub type PhediscR = crate::BitReader<Phedisc>;
impl PhediscR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Phedisc {
        match self.bits {
            true => Phedisc::En,
            false => Phedisc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Phedisc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Phedisc::Dis
    }
}
#[doc = "Field `PHEDISC` writer - Internal. Only to be used through TI provided API."]
pub type PhediscW<'a, REG> = crate::BitWriter<'a, REG, Phedisc>;
impl<'a, REG> PhediscW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Phedisc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Phedisc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dtstckvd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Dtstckvd> for bool {
    #[inline(always)]
    fn from(variant: Dtstckvd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DTSTCKVD` reader - Internal. Only to be used through TI provided API."]
pub type DtstckvdR = crate::BitReader<Dtstckvd>;
impl DtstckvdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtstckvd {
        match self.bits {
            true => Dtstckvd::One,
            false => Dtstckvd::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dtstckvd::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dtstckvd::Zero
    }
}
#[doc = "Field `DTSTCKVD` writer - Internal. Only to be used through TI provided API."]
pub type DtstckvdW<'a, REG> = crate::BitWriter<'a, REG, Dtstckvd>;
impl<'a, REG> DtstckvdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dtstckvd::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dtstckvd::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fcdem {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fcdem> for bool {
    #[inline(always)]
    fn from(variant: Fcdem) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FCDEM` reader - Internal. Only to be used through TI provided API."]
pub type FcdemR = crate::BitReader<Fcdem>;
impl FcdemR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fcdem {
        match self.bits {
            true => Fcdem::En,
            false => Fcdem::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fcdem::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fcdem::Dis
    }
}
#[doc = "Field `FCDEM` writer - Internal. Only to be used through TI provided API."]
pub type FcdemW<'a, REG> = crate::BitWriter<'a, REG, Fcdem>;
impl<'a, REG> FcdemW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdem::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdem::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pheadj {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pheadj> for bool {
    #[inline(always)]
    fn from(variant: Pheadj) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PHEADJ` reader - Internal. Only to be used through TI provided API."]
pub type PheadjR = crate::BitReader<Pheadj>;
impl PheadjR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pheadj {
        match self.bits {
            true => Pheadj::En,
            false => Pheadj::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pheadj::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pheadj::Dis
    }
}
#[doc = "Field `PHEADJ` writer - Internal. Only to be used through TI provided API."]
pub type PheadjW<'a, REG> = crate::BitWriter<'a, REG, Pheadj>;
impl<'a, REG> PheadjW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pheadj::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pheadj::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lfsyncatpeak {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Lfsyncatpeak> for bool {
    #[inline(always)]
    fn from(variant: Lfsyncatpeak) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LFSYNCATPEAK` reader - Internal. Only to be used through TI provided API."]
pub type LfsyncatpeakR = crate::BitReader<Lfsyncatpeak>;
impl LfsyncatpeakR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lfsyncatpeak {
        match self.bits {
            true => Lfsyncatpeak::En,
            false => Lfsyncatpeak::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lfsyncatpeak::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lfsyncatpeak::Dis
    }
}
#[doc = "Field `LFSYNCATPEAK` writer - Internal. Only to be used through TI provided API."]
pub type LfsyncatpeakW<'a, REG> = crate::BitWriter<'a, REG, Lfsyncatpeak>;
impl<'a, REG> LfsyncatpeakW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsyncatpeak::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsyncatpeak::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lfsyncatgrshft {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Lfsyncatgrshft> for bool {
    #[inline(always)]
    fn from(variant: Lfsyncatgrshft) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LFSYNCATGRSHFT` reader - Internal. Only to be used through TI provided API."]
pub type LfsyncatgrshftR = crate::BitReader<Lfsyncatgrshft>;
impl LfsyncatgrshftR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lfsyncatgrshft {
        match self.bits {
            true => Lfsyncatgrshft::En,
            false => Lfsyncatgrshft::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lfsyncatgrshft::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lfsyncatgrshft::Dis
    }
}
#[doc = "Field `LFSYNCATGRSHFT` writer - Internal. Only to be used through TI provided API."]
pub type LfsyncatgrshftW<'a, REG> = crate::BitWriter<'a, REG, Lfsyncatgrshft>;
impl<'a, REG> LfsyncatgrshftW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsyncatgrshft::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsyncatgrshft::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dco {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Dco> for bool {
    #[inline(always)]
    fn from(variant: Dco) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DCO` reader - Internal. Only to be used through TI provided API."]
pub type DcoR = crate::BitReader<Dco>;
impl DcoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dco {
        match self.bits {
            true => Dco::En,
            false => Dco::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dco::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dco::Dis
    }
}
#[doc = "Field `DCO` writer - Internal. Only to be used through TI provided API."]
pub type DcoW<'a, REG> = crate::BitWriter<'a, REG, Dco>;
impl<'a, REG> DcoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dco::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dco::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mtdcrstn(&self) -> MtdcrstnR {
        MtdcrstnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn modinit(&self) -> ModinitR {
        ModinitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mod_(&self) -> ModR {
        ModR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(&self) -> IirR {
        IirR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pllmon(&self) -> PllmonR {
        PllmonR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phedisc(&self) -> PhediscR {
        PhediscR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtstckvd(&self) -> DtstckvdR {
        DtstckvdR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcdem(&self) -> FcdemR {
        FcdemR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pheadj(&self) -> PheadjR {
        PheadjR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfsyncatpeak(&self) -> LfsyncatpeakR {
        LfsyncatpeakR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfsyncatgrshft(&self) -> LfsyncatgrshftR {
        LfsyncatgrshftR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dco(&self) -> DcoR {
        DcoR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mtdcrstn(&mut self) -> MtdcrstnW<Dloctl1Spec> {
        MtdcrstnW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn modinit(&mut self) -> ModinitW<Dloctl1Spec> {
        ModinitW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mod_(&mut self) -> ModW<Dloctl1Spec> {
        ModW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iir(&mut self) -> IirW<Dloctl1Spec> {
        IirW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pllmon(&mut self) -> PllmonW<Dloctl1Spec> {
        PllmonW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phedisc(&mut self) -> PhediscW<Dloctl1Spec> {
        PhediscW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dtstckvd(&mut self) -> DtstckvdW<Dloctl1Spec> {
        DtstckvdW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fcdem(&mut self) -> FcdemW<Dloctl1Spec> {
        FcdemW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pheadj(&mut self) -> PheadjW<Dloctl1Spec> {
        PheadjW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfsyncatpeak(&mut self) -> LfsyncatpeakW<Dloctl1Spec> {
        LfsyncatpeakW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfsyncatgrshft(&mut self) -> LfsyncatgrshftW<Dloctl1Spec> {
        LfsyncatgrshftW::new(self, 10)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dco(&mut self) -> DcoW<Dloctl1Spec> {
        DcoW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloctl1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dloctl1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dloctl1Spec;
impl crate::RegisterSpec for Dloctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dloctl1::R`](R) reader structure"]
impl crate::Readable for Dloctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`dloctl1::W`](W) writer structure"]
impl crate::Writable for Dloctl1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DLOCTL1 to value 0"]
impl crate::Resettable for Dloctl1Spec {
    const RESET_VALUE: u32 = 0;
}
