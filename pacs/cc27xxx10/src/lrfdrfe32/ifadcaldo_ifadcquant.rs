#[doc = "Register `IFADCALDO_IFADCQUANT` reader"]
pub type R = crate::R<IfadcaldoIfadcquantSpec>;
#[doc = "Register `IFADCALDO_IFADCQUANT` writer"]
pub type W = crate::W<IfadcaldoIfadcquantSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Quantthr {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Ones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Quantthr> for u8 {
    #[inline(always)]
    fn from(variant: Quantthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Quantthr {
    type Ux = u8;
}
impl crate::IsEnum for Quantthr {}
#[doc = "Field `QUANTTHR` reader - Internal. Only to be used through TI provided API."]
pub type QuantthrR = crate::FieldReader<Quantthr>;
impl QuantthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Quantthr> {
        match self.bits {
            7 => Some(Quantthr::Ones),
            0 => Some(Quantthr::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Quantthr::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Quantthr::Zeros
    }
}
#[doc = "Field `QUANTTHR` writer - Internal. Only to be used through TI provided API."]
pub type QuantthrW<'a, REG> = crate::FieldWriter<'a, REG, 3, Quantthr>;
impl<'a, REG> QuantthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Quantthr::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Quantthr::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autocal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Autocal> for bool {
    #[inline(always)]
    fn from(variant: Autocal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTOCAL` reader - Internal. Only to be used through TI provided API."]
pub type AutocalR = crate::BitReader<Autocal>;
impl AutocalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Autocal {
        match self.bits {
            true => Autocal::En,
            false => Autocal::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Autocal::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Autocal::Dis
    }
}
#[doc = "Field `AUTOCAL` writer - Internal. Only to be used through TI provided API."]
pub type AutocalW<'a, REG> = crate::BitWriter<'a, REG, Autocal>;
impl<'a, REG> AutocalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Autocal::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Autocal::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgcalmi {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    DbgcalImodb = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    DbgcalImodp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    DbgcalImodn = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    DbgcalImodz = 0,
}
impl From<Dbgcalmi> for u8 {
    #[inline(always)]
    fn from(variant: Dbgcalmi) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgcalmi {
    type Ux = u8;
}
impl crate::IsEnum for Dbgcalmi {}
#[doc = "Field `DBGCALMI` reader - Internal. Only to be used through TI provided API."]
pub type DbgcalmiR = crate::FieldReader<Dbgcalmi>;
impl DbgcalmiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgcalmi {
        match self.bits {
            3 => Dbgcalmi::DbgcalImodb,
            2 => Dbgcalmi::DbgcalImodp,
            1 => Dbgcalmi::DbgcalImodn,
            0 => Dbgcalmi::DbgcalImodz,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodb(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodp(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodn(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodz(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodz
    }
}
#[doc = "Field `DBGCALMI` writer - Internal. Only to be used through TI provided API."]
pub type DbgcalmiW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dbgcalmi, crate::Safe>;
impl<'a, REG> DbgcalmiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodb(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodp(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodn(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodz(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodz)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgcalmq {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    DbgcalQmodb = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    DbgcalQmodp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    DbgcalQmodn = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    DbgcalQmodz = 0,
}
impl From<Dbgcalmq> for u8 {
    #[inline(always)]
    fn from(variant: Dbgcalmq) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgcalmq {
    type Ux = u8;
}
impl crate::IsEnum for Dbgcalmq {}
#[doc = "Field `DBGCALMQ` reader - Internal. Only to be used through TI provided API."]
pub type DbgcalmqR = crate::FieldReader<Dbgcalmq>;
impl DbgcalmqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgcalmq {
        match self.bits {
            3 => Dbgcalmq::DbgcalQmodb,
            2 => Dbgcalmq::DbgcalQmodp,
            1 => Dbgcalmq::DbgcalQmodn,
            0 => Dbgcalmq::DbgcalQmodz,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodb(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodp(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodn(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodz(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodz
    }
}
#[doc = "Field `DBGCALMQ` writer - Internal. Only to be used through TI provided API."]
pub type DbgcalmqW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dbgcalmq, crate::Safe>;
impl<'a, REG> DbgcalmqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodb(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodp(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodn(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodz(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodz)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dbgcalleg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Neg = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Pos = 0,
}
impl From<Dbgcalleg> for bool {
    #[inline(always)]
    fn from(variant: Dbgcalleg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DBGCALLEG` reader - Internal. Only to be used through TI provided API."]
pub type DbgcallegR = crate::BitReader<Dbgcalleg>;
impl DbgcallegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgcalleg {
        match self.bits {
            true => Dbgcalleg::Neg,
            false => Dbgcalleg::Pos,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_neg(&self) -> bool {
        *self == Dbgcalleg::Neg
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pos(&self) -> bool {
        *self == Dbgcalleg::Pos
    }
}
#[doc = "Field `DBGCALLEG` writer - Internal. Only to be used through TI provided API."]
pub type DbgcallegW<'a, REG> = crate::BitWriter<'a, REG, Dbgcalleg>;
impl<'a, REG> DbgcallegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn neg(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalleg::Neg)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pos(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalleg::Pos)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgcalvalin {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Ones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Dbgcalvalin> for u8 {
    #[inline(always)]
    fn from(variant: Dbgcalvalin) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgcalvalin {
    type Ux = u8;
}
impl crate::IsEnum for Dbgcalvalin {}
#[doc = "Field `DBGCALVALIN` reader - Internal. Only to be used through TI provided API."]
pub type DbgcalvalinR = crate::FieldReader<Dbgcalvalin>;
impl DbgcalvalinR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dbgcalvalin> {
        match self.bits {
            31 => Some(Dbgcalvalin::Ones),
            0 => Some(Dbgcalvalin::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Dbgcalvalin::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Dbgcalvalin::Zeros
    }
}
#[doc = "Field `DBGCALVALIN` writer - Internal. Only to be used through TI provided API."]
pub type DbgcalvalinW<'a, REG> = crate::FieldWriter<'a, REG, 5, Dbgcalvalin>;
impl<'a, REG> DbgcalvalinW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalvalin::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalvalin::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Clkdlytrim {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Clkdlytrim> for u8 {
    #[inline(always)]
    fn from(variant: Clkdlytrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Clkdlytrim {
    type Ux = u8;
}
impl crate::IsEnum for Clkdlytrim {}
#[doc = "Field `CLKDLYTRIM` reader - Internal. Only to be used through TI provided API."]
pub type ClkdlytrimR = crate::FieldReader<Clkdlytrim>;
impl ClkdlytrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Clkdlytrim> {
        match self.bits {
            3 => Some(Clkdlytrim::Ones),
            0 => Some(Clkdlytrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Clkdlytrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Clkdlytrim::Zeros
    }
}
#[doc = "Field `CLKDLYTRIM` writer - Internal. Only to be used through TI provided API."]
pub type ClkdlytrimW<'a, REG> = crate::FieldWriter<'a, REG, 2, Clkdlytrim>;
impl<'a, REG> ClkdlytrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Clkdlytrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Clkdlytrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ctl> for bool {
    #[inline(always)]
    fn from(variant: Ctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTL` reader - Internal. Only to be used through TI provided API."]
pub type CtlR = crate::BitReader<Ctl>;
impl CtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctl {
        match self.bits {
            true => Ctl::En,
            false => Ctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctl::Dis
    }
}
#[doc = "Field `CTL` writer - Internal. Only to be used through TI provided API."]
pub type CtlW<'a, REG> = crate::BitWriter<'a, REG, Ctl>;
impl<'a, REG> CtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clamp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Clamp> for bool {
    #[inline(always)]
    fn from(variant: Clamp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLAMP` reader - Internal. Only to be used through TI provided API."]
pub type ClampR = crate::BitReader<Clamp>;
impl ClampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clamp {
        match self.bits {
            true => Clamp::En,
            false => Clamp::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clamp::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clamp::Dis
    }
}
#[doc = "Field `CLAMP` writer - Internal. Only to be used through TI provided API."]
pub type ClampW<'a, REG> = crate::BitWriter<'a, REG, Clamp>;
impl<'a, REG> ClampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clamp::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clamp::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypass {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypass> for bool {
    #[inline(always)]
    fn from(variant: Bypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPASS` reader - Internal. Only to be used through TI provided API."]
pub type BypassR = crate::BitReader<Bypass>;
impl BypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypass {
        match self.bits {
            true => Bypass::En,
            false => Bypass::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypass::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypass::Dis
    }
}
#[doc = "Field `BYPASS` writer - Internal. Only to be used through TI provided API."]
pub type BypassW<'a, REG> = crate::BitWriter<'a, REG, Bypass>;
impl<'a, REG> BypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Itest {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Itest> for bool {
    #[inline(always)]
    fn from(variant: Itest) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ITEST` reader - Internal. Only to be used through TI provided API."]
pub type ItestR = crate::BitReader<Itest>;
impl ItestR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Itest {
        match self.bits {
            true => Itest::En,
            false => Itest::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Itest::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Itest::Dis
    }
}
#[doc = "Field `ITEST` writer - Internal. Only to be used through TI provided API."]
pub type ItestW<'a, REG> = crate::BitWriter<'a, REG, Itest>;
impl<'a, REG> ItestW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Itest::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Itest::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atestout {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestout> for bool {
    #[inline(always)]
    fn from(variant: Atestout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTOUT` reader - Internal. Only to be used through TI provided API."]
pub type AtestoutR = crate::BitReader<Atestout>;
impl AtestoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestout {
        match self.bits {
            true => Atestout::En,
            false => Atestout::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestout::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestout::Dis
    }
}
#[doc = "Field `ATESTOUT` writer - Internal. Only to be used through TI provided API."]
pub type AtestoutW<'a, REG> = crate::BitWriter<'a, REG, Atestout>;
impl<'a, REG> AtestoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestout::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestout::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atestinputref {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestinputref> for bool {
    #[inline(always)]
    fn from(variant: Atestinputref) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTINPUTREF` reader - Internal. Only to be used through TI provided API."]
pub type AtestinputrefR = crate::BitReader<Atestinputref>;
impl AtestinputrefR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestinputref {
        match self.bits {
            true => Atestinputref::En,
            false => Atestinputref::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestinputref::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestinputref::Dis
    }
}
#[doc = "Field `ATESTINPUTREF` writer - Internal. Only to be used through TI provided API."]
pub type AtestinputrefW<'a, REG> = crate::BitWriter<'a, REG, Atestinputref>;
impl<'a, REG> AtestinputrefW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestinputref::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestinputref::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atesterramp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atesterramp> for bool {
    #[inline(always)]
    fn from(variant: Atesterramp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTERRAMP` reader - Internal. Only to be used through TI provided API."]
pub type AtesterrampR = crate::BitReader<Atesterramp>;
impl AtesterrampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atesterramp {
        match self.bits {
            true => Atesterramp::En,
            false => Atesterramp::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atesterramp::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atesterramp::Dis
    }
}
#[doc = "Field `ATESTERRAMP` writer - Internal. Only to be used through TI provided API."]
pub type AtesterrampW<'a, REG> = crate::BitWriter<'a, REG, Atesterramp>;
impl<'a, REG> AtesterrampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atesterramp::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atesterramp::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dummy {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Disn = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Enn = 0,
}
impl From<Dummy> for bool {
    #[inline(always)]
    fn from(variant: Dummy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DUMMY` reader - Internal. Only to be used through TI provided API."]
pub type DummyR = crate::BitReader<Dummy>;
impl DummyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dummy {
        match self.bits {
            true => Dummy::Disn,
            false => Dummy::Enn,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disn(&self) -> bool {
        *self == Dummy::Disn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enn(&self) -> bool {
        *self == Dummy::Enn
    }
}
#[doc = "Field `DUMMY` writer - Internal. Only to be used through TI provided API."]
pub type DummyW<'a, REG> = crate::BitWriter<'a, REG, Dummy>;
impl<'a, REG> DummyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disn(self) -> &'a mut crate::W<REG> {
        self.variant(Dummy::Disn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enn(self) -> &'a mut crate::W<REG> {
        self.variant(Dummy::Enn)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trimout {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Ones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Trimout> for u8 {
    #[inline(always)]
    fn from(variant: Trimout) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trimout {
    type Ux = u8;
}
impl crate::IsEnum for Trimout {}
#[doc = "Field `TRIMOUT` reader - Internal. Only to be used through TI provided API."]
pub type TrimoutR = crate::FieldReader<Trimout>;
impl TrimoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trimout> {
        match self.bits {
            63 => Some(Trimout::Ones),
            0 => Some(Trimout::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Trimout::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Trimout::Zeros
    }
}
#[doc = "Field `TRIMOUT` writer - Internal. Only to be used through TI provided API."]
pub type TrimoutW<'a, REG> = crate::FieldWriter<'a, REG, 6, Trimout>;
impl<'a, REG> TrimoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Trimout::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Trimout::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atestvssana {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestvssana> for bool {
    #[inline(always)]
    fn from(variant: Atestvssana) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTVSSANA` reader - Internal. Only to be used through TI provided API."]
pub type AtestvssanaR = crate::BitReader<Atestvssana>;
impl AtestvssanaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestvssana {
        match self.bits {
            true => Atestvssana::En,
            false => Atestvssana::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestvssana::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestvssana::Dis
    }
}
#[doc = "Field `ATESTVSSANA` writer - Internal. Only to be used through TI provided API."]
pub type AtestvssanaW<'a, REG> = crate::BitWriter<'a, REG, Atestvssana>;
impl<'a, REG> AtestvssanaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestvssana::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestvssana::Dis)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn quantthr(&self) -> QuantthrR {
        QuantthrR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn autocal(&self) -> AutocalR {
        AutocalR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalmi(&self) -> DbgcalmiR {
        DbgcalmiR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalmq(&self) -> DbgcalmqR {
        DbgcalmqR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalleg(&self) -> DbgcallegR {
        DbgcallegR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalvalin(&self) -> DbgcalvalinR {
        DbgcalvalinR::new(((self.bits >> 9) & 0x1f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkdlytrim(&self) -> ClkdlytrimR {
        ClkdlytrimR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ctl(&self) -> CtlR {
        CtlR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clamp(&self) -> ClampR {
        ClampR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypass(&self) -> BypassR {
        BypassR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn itest(&self) -> ItestR {
        ItestR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atestout(&self) -> AtestoutR {
        AtestoutR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atestinputref(&self) -> AtestinputrefR {
        AtestinputrefR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atesterramp(&self) -> AtesterrampR {
        AtesterrampR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dummy(&self) -> DummyR {
        DummyR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trimout(&self) -> TrimoutR {
        TrimoutR::new(((self.bits >> 24) & 0x3f) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atestvssana(&self) -> AtestvssanaR {
        AtestvssanaR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn quantthr(&mut self) -> QuantthrW<IfadcaldoIfadcquantSpec> {
        QuantthrW::new(self, 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn autocal(&mut self) -> AutocalW<IfadcaldoIfadcquantSpec> {
        AutocalW::new(self, 3)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalmi(&mut self) -> DbgcalmiW<IfadcaldoIfadcquantSpec> {
        DbgcalmiW::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalmq(&mut self) -> DbgcalmqW<IfadcaldoIfadcquantSpec> {
        DbgcalmqW::new(self, 6)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalleg(&mut self) -> DbgcallegW<IfadcaldoIfadcquantSpec> {
        DbgcallegW::new(self, 8)
    }
    #[doc = "Bits 9:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalvalin(&mut self) -> DbgcalvalinW<IfadcaldoIfadcquantSpec> {
        DbgcalvalinW::new(self, 9)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkdlytrim(&mut self) -> ClkdlytrimW<IfadcaldoIfadcquantSpec> {
        ClkdlytrimW::new(self, 14)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<IfadcaldoIfadcquantSpec> {
        CtlW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clamp(&mut self) -> ClampW<IfadcaldoIfadcquantSpec> {
        ClampW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypass(&mut self) -> BypassW<IfadcaldoIfadcquantSpec> {
        BypassW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itest(&mut self) -> ItestW<IfadcaldoIfadcquantSpec> {
        ItestW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestout(&mut self) -> AtestoutW<IfadcaldoIfadcquantSpec> {
        AtestoutW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestinputref(&mut self) -> AtestinputrefW<IfadcaldoIfadcquantSpec> {
        AtestinputrefW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atesterramp(&mut self) -> AtesterrampW<IfadcaldoIfadcquantSpec> {
        AtesterrampW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dummy(&mut self) -> DummyW<IfadcaldoIfadcquantSpec> {
        DummyW::new(self, 23)
    }
    #[doc = "Bits 24:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trimout(&mut self) -> TrimoutW<IfadcaldoIfadcquantSpec> {
        TrimoutW::new(self, 24)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestvssana(&mut self) -> AtestvssanaW<IfadcaldoIfadcquantSpec> {
        AtestvssanaW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcaldo_ifadcquant::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcaldo_ifadcquant::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadcaldoIfadcquantSpec;
impl crate::RegisterSpec for IfadcaldoIfadcquantSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadcaldo_ifadcquant::R`](R) reader structure"]
impl crate::Readable for IfadcaldoIfadcquantSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadcaldo_ifadcquant::W`](W) writer structure"]
impl crate::Writable for IfadcaldoIfadcquantSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCALDO_IFADCQUANT to value 0"]
impl crate::Resettable for IfadcaldoIfadcquantSpec {
    const RESET_VALUE: u32 = 0;
}
