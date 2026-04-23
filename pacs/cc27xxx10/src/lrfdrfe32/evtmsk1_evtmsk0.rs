#[doc = "Register `EVTMSK1_EVTMSK0` reader"]
pub type R = crate::R<Evtmsk1Evtmsk0Spec>;
#[doc = "Register `EVTMSK1_EVTMSK0` writer"]
pub type W = crate::W<Evtmsk1Evtmsk0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfeapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rfeapi> for bool {
    #[inline(always)]
    fn from(variant: Rfeapi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEAPI` reader - Internal. Only to be used through TI provided API."]
pub type RfeapiR = crate::BitReader<Rfeapi>;
impl RfeapiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfeapi {
        match self.bits {
            true => Rfeapi::En,
            false => Rfeapi::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rfeapi::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rfeapi::Dis
    }
}
#[doc = "Field `RFEAPI` writer - Internal. Only to be used through TI provided API."]
pub type RfeapiW<'a, REG> = crate::BitWriter<'a, REG, Rfeapi>;
impl<'a, REG> RfeapiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rfeapi::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rfeapi::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Timer> for bool {
    #[inline(always)]
    fn from(variant: Timer) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER` reader - Internal. Only to be used through TI provided API."]
pub type TimerR = crate::BitReader<Timer>;
impl TimerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timer {
        match self.bits {
            true => Timer::En,
            false => Timer::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timer::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timer::Dis
    }
}
#[doc = "Field `TIMER` writer - Internal. Only to be used through TI provided API."]
pub type TimerW<'a, REG> = crate::BitWriter<'a, REG, Timer>;
impl<'a, REG> TimerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Acc0> for bool {
    #[inline(always)]
    fn from(variant: Acc0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACC0` reader - Internal. Only to be used through TI provided API."]
pub type Acc0R = crate::BitReader<Acc0>;
impl Acc0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Acc0 {
        match self.bits {
            true => Acc0::En,
            false => Acc0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Acc0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Acc0::Dis
    }
}
#[doc = "Field `ACC0` writer - Internal. Only to be used through TI provided API."]
pub type Acc0W<'a, REG> = crate::BitWriter<'a, REG, Acc0>;
impl<'a, REG> Acc0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Acc0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Acc0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Acc1> for bool {
    #[inline(always)]
    fn from(variant: Acc1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACC1` reader - Internal. Only to be used through TI provided API."]
pub type Acc1R = crate::BitReader<Acc1>;
impl Acc1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Acc1 {
        match self.bits {
            true => Acc1::En,
            false => Acc1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Acc1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Acc1::Dis
    }
}
#[doc = "Field `ACC1` writer - Internal. Only to be used through TI provided API."]
pub type Acc1W<'a, REG> = crate::BitWriter<'a, REG, Acc1>;
impl<'a, REG> Acc1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Acc1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Acc1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmcmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmcmd> for bool {
    #[inline(always)]
    fn from(variant: Mdmcmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMCMD` reader - Internal. Only to be used through TI provided API."]
pub type MdmcmdR = crate::BitReader<Mdmcmd>;
impl MdmcmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmcmd {
        match self.bits {
            true => Mdmcmd::En,
            false => Mdmcmd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmcmd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmcmd::Dis
    }
}
#[doc = "Field `MDMCMD` writer - Internal. Only to be used through TI provided API."]
pub type MdmcmdW<'a, REG> = crate::BitWriter<'a, REG, Mdmcmd>;
impl<'a, REG> MdmcmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmd::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmd::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Counter> for bool {
    #[inline(always)]
    fn from(variant: Counter) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `COUNTER` reader - Internal. Only to be used through TI provided API."]
pub type CounterR = crate::BitReader<Counter>;
impl CounterR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Counter {
        match self.bits {
            true => Counter::En,
            false => Counter::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Counter::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Counter::Dis
    }
}
#[doc = "Field `COUNTER` writer - Internal. Only to be used through TI provided API."]
pub type CounterW<'a, REG> = crate::BitWriter<'a, REG, Counter>;
impl<'a, REG> CounterW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pbecmd> for bool {
    #[inline(always)]
    fn from(variant: Pbecmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBECMD` reader - Internal. Only to be used through TI provided API."]
pub type PbecmdR = crate::BitReader<Pbecmd>;
impl PbecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbecmd {
        match self.bits {
            true => Pbecmd::En,
            false => Pbecmd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbecmd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbecmd::Dis
    }
}
#[doc = "Field `PBECMD` writer - Internal. Only to be used through TI provided API."]
pub type PbecmdW<'a, REG> = crate::BitWriter<'a, REG, Pbecmd>;
impl<'a, REG> PbecmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dlo {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Dlo> for bool {
    #[inline(always)]
    fn from(variant: Dlo) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DLO` reader - Internal. Only to be used through TI provided API."]
pub type DloR = crate::BitReader<Dlo>;
impl DloR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlo {
        match self.bits {
            true => Dlo::En,
            false => Dlo::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dlo::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dlo::Dis
    }
}
#[doc = "Field `DLO` writer - Internal. Only to be used through TI provided API."]
pub type DloW<'a, REG> = crate::BitWriter<'a, REG, Dlo>;
impl<'a, REG> DloW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dlo::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dlo::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmrfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmrfedat> for bool {
    #[inline(always)]
    fn from(variant: Mdmrfedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMRFEDAT` reader - Internal. Only to be used through TI provided API."]
pub type MdmrfedatR = crate::BitReader<Mdmrfedat>;
impl MdmrfedatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmrfedat {
        match self.bits {
            true => Mdmrfedat::En,
            false => Mdmrfedat::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmrfedat::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmrfedat::Dis
    }
}
#[doc = "Field `MDMRFEDAT` writer - Internal. Only to be used through TI provided API."]
pub type MdmrfedatW<'a, REG> = crate::BitWriter<'a, REG, Mdmrfedat>;
impl<'a, REG> MdmrfedatW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmrfedat::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmrfedat::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pberfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pberfedat> for bool {
    #[inline(always)]
    fn from(variant: Pberfedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBERFEDAT` reader - Internal. Only to be used through TI provided API."]
pub type PberfedatR = crate::BitReader<Pberfedat>;
impl PberfedatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pberfedat {
        match self.bits {
            true => Pberfedat::En,
            false => Pberfedat::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pberfedat::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pberfedat::Dis
    }
}
#[doc = "Field `PBERFEDAT` writer - Internal. Only to be used through TI provided API."]
pub type PberfedatW<'a, REG> = crate::BitWriter<'a, REG, Pberfedat>;
impl<'a, REG> PberfedatW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pberfedat::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pberfedat::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systcmp0> for bool {
    #[inline(always)]
    fn from(variant: Systcmp0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP0` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp0R = crate::BitReader<Systcmp0>;
impl Systcmp0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp0 {
        match self.bits {
            true => Systcmp0::En,
            false => Systcmp0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systcmp0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systcmp0::Dis
    }
}
#[doc = "Field `SYSTCMP0` writer - Internal. Only to be used through TI provided API."]
pub type Systcmp0W<'a, REG> = crate::BitWriter<'a, REG, Systcmp0>;
impl<'a, REG> Systcmp0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systcmp1> for bool {
    #[inline(always)]
    fn from(variant: Systcmp1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP1` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp1R = crate::BitReader<Systcmp1>;
impl Systcmp1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp1 {
        match self.bits {
            true => Systcmp1::En,
            false => Systcmp1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systcmp1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systcmp1::Dis
    }
}
#[doc = "Field `SYSTCMP1` writer - Internal. Only to be used through TI provided API."]
pub type Systcmp1W<'a, REG> = crate::BitWriter<'a, REG, Systcmp1>;
impl<'a, REG> Systcmp1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systcmp2> for bool {
    #[inline(always)]
    fn from(variant: Systcmp2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP2` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp2R = crate::BitReader<Systcmp2>;
impl Systcmp2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp2 {
        match self.bits {
            true => Systcmp2::En,
            false => Systcmp2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systcmp2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systcmp2::Dis
    }
}
#[doc = "Field `SYSTCMP2` writer - Internal. Only to be used through TI provided API."]
pub type Systcmp2W<'a, REG> = crate::BitWriter<'a, REG, Systcmp2>;
impl<'a, REG> Systcmp2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp2::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp2::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RSTOP` reader - Internal. Only to be used through TI provided API."]
pub type S2rstopR = crate::BitReader<S2rstop>;
impl S2rstopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S2rstop {
        match self.bits {
            true => S2rstop::En,
            false => S2rstop::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == S2rstop::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == S2rstop::Dis
    }
}
#[doc = "Field `S2RSTOP` writer - Internal. Only to be used through TI provided API."]
pub type S2rstopW<'a, REG> = crate::BitWriter<'a, REG, S2rstop>;
impl<'a, REG> S2rstopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Magnthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Magnthr> for bool {
    #[inline(always)]
    fn from(variant: Magnthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MAGNTHR` reader - Internal. Only to be used through TI provided API."]
pub type MagnthrR = crate::BitReader<Magnthr>;
impl MagnthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Magnthr {
        match self.bits {
            true => Magnthr::En,
            false => Magnthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Magnthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Magnthr::Dis
    }
}
#[doc = "Field `MAGNTHR` writer - Internal. Only to be used through TI provided API."]
pub type MagnthrW<'a, REG> = crate::BitWriter<'a, REG, Magnthr>;
impl<'a, REG> MagnthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Magnthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Magnthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi0> for bool {
    #[inline(always)]
    fn from(variant: Gpi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI0` reader - Internal. Only to be used through TI provided API."]
pub type Gpi0R = crate::BitReader<Gpi0>;
impl Gpi0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi0 {
        match self.bits {
            true => Gpi0::En,
            false => Gpi0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi0::Dis
    }
}
#[doc = "Field `GPI0` writer - Internal. Only to be used through TI provided API."]
pub type Gpi0W<'a, REG> = crate::BitWriter<'a, REG, Gpi0>;
impl<'a, REG> Gpi0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi1> for bool {
    #[inline(always)]
    fn from(variant: Gpi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI1` reader - Internal. Only to be used through TI provided API."]
pub type Gpi1R = crate::BitReader<Gpi1>;
impl Gpi1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi1 {
        match self.bits {
            true => Gpi1::En,
            false => Gpi1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi1::Dis
    }
}
#[doc = "Field `GPI1` writer - Internal. Only to be used through TI provided API."]
pub type Gpi1W<'a, REG> = crate::BitWriter<'a, REG, Gpi1>;
impl<'a, REG> Gpi1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi2> for bool {
    #[inline(always)]
    fn from(variant: Gpi2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI2` reader - Internal. Only to be used through TI provided API."]
pub type Gpi2R = crate::BitReader<Gpi2>;
impl Gpi2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi2 {
        match self.bits {
            true => Gpi2::En,
            false => Gpi2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi2::Dis
    }
}
#[doc = "Field `GPI2` writer - Internal. Only to be used through TI provided API."]
pub type Gpi2W<'a, REG> = crate::BitWriter<'a, REG, Gpi2>;
impl<'a, REG> Gpi2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi2::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi2::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi3> for bool {
    #[inline(always)]
    fn from(variant: Gpi3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI3` reader - Internal. Only to be used through TI provided API."]
pub type Gpi3R = crate::BitReader<Gpi3>;
impl Gpi3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi3 {
        match self.bits {
            true => Gpi3::En,
            false => Gpi3::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi3::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi3::Dis
    }
}
#[doc = "Field `GPI3` writer - Internal. Only to be used through TI provided API."]
pub type Gpi3W<'a, REG> = crate::BitWriter<'a, REG, Gpi3>;
impl<'a, REG> Gpi3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi3::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi3::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi4> for bool {
    #[inline(always)]
    fn from(variant: Gpi4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI4` reader - Internal. Only to be used through TI provided API."]
pub type Gpi4R = crate::BitReader<Gpi4>;
impl Gpi4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi4 {
        match self.bits {
            true => Gpi4::En,
            false => Gpi4::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi4::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi4::Dis
    }
}
#[doc = "Field `GPI4` writer - Internal. Only to be used through TI provided API."]
pub type Gpi4W<'a, REG> = crate::BitWriter<'a, REG, Gpi4>;
impl<'a, REG> Gpi4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi4::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi4::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi5> for bool {
    #[inline(always)]
    fn from(variant: Gpi5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI5` reader - Internal. Only to be used through TI provided API."]
pub type Gpi5R = crate::BitReader<Gpi5>;
impl Gpi5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi5 {
        match self.bits {
            true => Gpi5::En,
            false => Gpi5::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi5::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi5::Dis
    }
}
#[doc = "Field `GPI5` writer - Internal. Only to be used through TI provided API."]
pub type Gpi5W<'a, REG> = crate::BitWriter<'a, REG, Gpi5>;
impl<'a, REG> Gpi5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi5::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi5::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi6> for bool {
    #[inline(always)]
    fn from(variant: Gpi6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI6` reader - Internal. Only to be used through TI provided API."]
pub type Gpi6R = crate::BitReader<Gpi6>;
impl Gpi6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi6 {
        match self.bits {
            true => Gpi6::En,
            false => Gpi6::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi6::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi6::Dis
    }
}
#[doc = "Field `GPI6` writer - Internal. Only to be used through TI provided API."]
pub type Gpi6W<'a, REG> = crate::BitWriter<'a, REG, Gpi6>;
impl<'a, REG> Gpi6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi6::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi6::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi7> for bool {
    #[inline(always)]
    fn from(variant: Gpi7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI7` reader - Internal. Only to be used through TI provided API."]
pub type Gpi7R = crate::BitReader<Gpi7>;
impl Gpi7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi7 {
        match self.bits {
            true => Gpi7::En,
            false => Gpi7::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi7::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi7::Dis
    }
}
#[doc = "Field `GPI7` writer - Internal. Only to be used through TI provided API."]
pub type Gpi7W<'a, REG> = crate::BitWriter<'a, REG, Gpi7>;
impl<'a, REG> Gpi7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi7::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi7::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lol {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Lol> for bool {
    #[inline(always)]
    fn from(variant: Lol) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOL` reader - Internal. Only to be used through TI provided API."]
pub type LolR = crate::BitReader<Lol>;
impl LolR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lol {
        match self.bits {
            true => Lol::En,
            false => Lol::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lol::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lol::Dis
    }
}
#[doc = "Field `LOL` writer - Internal. Only to be used through TI provided API."]
pub type LolW<'a, REG> = crate::BitWriter<'a, REG, Lol>;
impl<'a, REG> LolW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lol::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lol::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Lock> for bool {
    #[inline(always)]
    fn from(variant: Lock) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOCK` reader - Internal. Only to be used through TI provided API."]
pub type LockR = crate::BitReader<Lock>;
impl LockR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lock {
        match self.bits {
            true => Lock::En,
            false => Lock::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lock::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lock::Dis
    }
}
#[doc = "Field `LOCK` writer - Internal. Only to be used through TI provided API."]
pub type LockW<'a, REG> = crate::BitWriter<'a, REG, Lock>;
impl<'a, REG> LockW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lock::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lock::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fabvthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fabvthr> for bool {
    #[inline(always)]
    fn from(variant: Fabvthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FABVTHR` reader - Internal. Only to be used through TI provided API."]
pub type FabvthrR = crate::BitReader<Fabvthr>;
impl FabvthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fabvthr {
        match self.bits {
            true => Fabvthr::En,
            false => Fabvthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fabvthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fabvthr::Dis
    }
}
#[doc = "Field `FABVTHR` writer - Internal. Only to be used through TI provided API."]
pub type FabvthrW<'a, REG> = crate::BitWriter<'a, REG, Fabvthr>;
impl<'a, REG> FabvthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fabvthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fabvthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fblwthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fblwthr> for bool {
    #[inline(always)]
    fn from(variant: Fblwthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FBLWTHR` reader - Internal. Only to be used through TI provided API."]
pub type FblwthrR = crate::BitReader<Fblwthr>;
impl FblwthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fblwthr {
        match self.bits {
            true => Fblwthr::En,
            false => Fblwthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fblwthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fblwthr::Dis
    }
}
#[doc = "Field `FBLWTHR` writer - Internal. Only to be used through TI provided API."]
pub type FblwthrW<'a, REG> = crate::BitWriter<'a, REG, Fblwthr>;
impl<'a, REG> FblwthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fblwthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fblwthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Refclk> for bool {
    #[inline(always)]
    fn from(variant: Refclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFCLK` reader - Internal. Only to be used through TI provided API."]
pub type RefclkR = crate::BitReader<Refclk>;
impl RefclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Refclk {
        match self.bits {
            true => Refclk::En,
            false => Refclk::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Refclk::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Refclk::Dis
    }
}
#[doc = "Field `REFCLK` writer - Internal. Only to be used through TI provided API."]
pub type RefclkW<'a, REG> = crate::BitWriter<'a, REG, Refclk>;
impl<'a, REG> RefclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prerefclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Prerefclk> for bool {
    #[inline(always)]
    fn from(variant: Prerefclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PREREFCLK` reader - Internal. Only to be used through TI provided API."]
pub type PrerefclkR = crate::BitReader<Prerefclk>;
impl PrerefclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Prerefclk {
        match self.bits {
            true => Prerefclk::En,
            false => Prerefclk::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Prerefclk::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Prerefclk::Dis
    }
}
#[doc = "Field `PREREFCLK` writer - Internal. Only to be used through TI provided API."]
pub type PrerefclkW<'a, REG> = crate::BitWriter<'a, REG, Prerefclk>;
impl<'a, REG> PrerefclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Prerefclk::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Prerefclk::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfeapi(&self) -> RfeapiR {
        RfeapiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer(&self) -> TimerR {
        TimerR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc0(&self) -> Acc0R {
        Acc0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc1(&self) -> Acc1R {
        Acc1R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmd(&self) -> MdmcmdR {
        MdmcmdR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn counter(&self) -> CounterR {
        CounterR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbecmd(&self) -> PbecmdR {
        PbecmdR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dlo(&self) -> DloR {
        DloR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmrfedat(&self) -> MdmrfedatR {
        MdmrfedatR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pberfedat(&self) -> PberfedatR {
        PberfedatR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp0(&self) -> Systcmp0R {
        Systcmp0R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp1(&self) -> Systcmp1R {
        Systcmp1R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp2(&self) -> Systcmp2R {
        Systcmp2R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rstop(&self) -> S2rstopR {
        S2rstopR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnthr(&self) -> MagnthrR {
        MagnthrR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi0(&self) -> Gpi0R {
        Gpi0R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi1(&self) -> Gpi1R {
        Gpi1R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi2(&self) -> Gpi2R {
        Gpi2R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi3(&self) -> Gpi3R {
        Gpi3R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi4(&self) -> Gpi4R {
        Gpi4R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi5(&self) -> Gpi5R {
        Gpi5R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi6(&self) -> Gpi6R {
        Gpi6R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi7(&self) -> Gpi7R {
        Gpi7R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lol(&self) -> LolR {
        LolR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lock(&self) -> LockR {
        LockR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fabvthr(&self) -> FabvthrR {
        FabvthrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fblwthr(&self) -> FblwthrR {
        FblwthrR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk(&self) -> RefclkR {
        RefclkR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn prerefclk(&self) -> PrerefclkR {
        PrerefclkR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfeapi(&mut self) -> RfeapiW<Evtmsk1Evtmsk0Spec> {
        RfeapiW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer(&mut self) -> TimerW<Evtmsk1Evtmsk0Spec> {
        TimerW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acc0(&mut self) -> Acc0W<Evtmsk1Evtmsk0Spec> {
        Acc0W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acc1(&mut self) -> Acc1W<Evtmsk1Evtmsk0Spec> {
        Acc1W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmcmd(&mut self) -> MdmcmdW<Evtmsk1Evtmsk0Spec> {
        MdmcmdW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn counter(&mut self) -> CounterW<Evtmsk1Evtmsk0Spec> {
        CounterW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbecmd(&mut self) -> PbecmdW<Evtmsk1Evtmsk0Spec> {
        PbecmdW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dlo(&mut self) -> DloW<Evtmsk1Evtmsk0Spec> {
        DloW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmrfedat(&mut self) -> MdmrfedatW<Evtmsk1Evtmsk0Spec> {
        MdmrfedatW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pberfedat(&mut self) -> PberfedatW<Evtmsk1Evtmsk0Spec> {
        PberfedatW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcmp0(&mut self) -> Systcmp0W<Evtmsk1Evtmsk0Spec> {
        Systcmp0W::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcmp1(&mut self) -> Systcmp1W<Evtmsk1Evtmsk0Spec> {
        Systcmp1W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcmp2(&mut self) -> Systcmp2W<Evtmsk1Evtmsk0Spec> {
        Systcmp2W::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rstop(&mut self) -> S2rstopW<Evtmsk1Evtmsk0Spec> {
        S2rstopW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn magnthr(&mut self) -> MagnthrW<Evtmsk1Evtmsk0Spec> {
        MagnthrW::new(self, 14)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi0(&mut self) -> Gpi0W<Evtmsk1Evtmsk0Spec> {
        Gpi0W::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi1(&mut self) -> Gpi1W<Evtmsk1Evtmsk0Spec> {
        Gpi1W::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi2(&mut self) -> Gpi2W<Evtmsk1Evtmsk0Spec> {
        Gpi2W::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi3(&mut self) -> Gpi3W<Evtmsk1Evtmsk0Spec> {
        Gpi3W::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi4(&mut self) -> Gpi4W<Evtmsk1Evtmsk0Spec> {
        Gpi4W::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi5(&mut self) -> Gpi5W<Evtmsk1Evtmsk0Spec> {
        Gpi5W::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi6(&mut self) -> Gpi6W<Evtmsk1Evtmsk0Spec> {
        Gpi6W::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi7(&mut self) -> Gpi7W<Evtmsk1Evtmsk0Spec> {
        Gpi7W::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lol(&mut self) -> LolW<Evtmsk1Evtmsk0Spec> {
        LolW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lock(&mut self) -> LockW<Evtmsk1Evtmsk0Spec> {
        LockW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fabvthr(&mut self) -> FabvthrW<Evtmsk1Evtmsk0Spec> {
        FabvthrW::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fblwthr(&mut self) -> FblwthrW<Evtmsk1Evtmsk0Spec> {
        FblwthrW::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refclk(&mut self) -> RefclkW<Evtmsk1Evtmsk0Spec> {
        RefclkW::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn prerefclk(&mut self) -> PrerefclkW<Evtmsk1Evtmsk0Spec> {
        PrerefclkW::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk1_evtmsk0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk1_evtmsk0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtmsk1Evtmsk0Spec;
impl crate::RegisterSpec for Evtmsk1Evtmsk0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk1_evtmsk0::R`](R) reader structure"]
impl crate::Readable for Evtmsk1Evtmsk0Spec {}
#[doc = "`write(|w| ..)` method takes [`evtmsk1_evtmsk0::W`](W) writer structure"]
impl crate::Writable for Evtmsk1Evtmsk0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTMSK1_EVTMSK0 to value 0"]
impl crate::Resettable for Evtmsk1Evtmsk0Spec {
    const RESET_VALUE: u32 = 0;
}
