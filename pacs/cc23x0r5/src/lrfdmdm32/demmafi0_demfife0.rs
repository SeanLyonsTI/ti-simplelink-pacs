#[doc = "Register `DEMMAFI0_DEMFIFE0` reader"]
pub type R = crate::R<Demmafi0Demfife0Spec>;
#[doc = "Register `DEMMAFI0_DEMFIFE0` writer"]
pub type W = crate::W<Demmafi0Demfife0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iiren {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Iiren> for bool {
    #[inline(always)]
    fn from(variant: Iiren) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IIREN` reader - Internal. Only to be used through TI provided API."]
pub type IirenR = crate::BitReader<Iiren>;
impl IirenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iiren {
        match self.bits {
            true => Iiren::On,
            false => Iiren::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Iiren::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Iiren::Off
    }
}
#[doc = "Field `IIREN` writer - Internal. Only to be used through TI provided API."]
pub type IirenW<'a, REG> = crate::BitWriter<'a, REG, Iiren>;
impl<'a, REG> IirenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Iiren::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Iiren::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Iirgain {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Div1024 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Div512 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Div256 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Div128 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div64 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div32 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div16 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Iirgain> for u8 {
    #[inline(always)]
    fn from(variant: Iirgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Iirgain {
    type Ux = u8;
}
impl crate::IsEnum for Iirgain {}
#[doc = "Field `IIRGAIN` reader - Internal. Only to be used through TI provided API."]
pub type IirgainR = crate::FieldReader<Iirgain>;
impl IirgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iirgain {
        match self.bits {
            7 => Iirgain::Div1024,
            6 => Iirgain::Div512,
            5 => Iirgain::Div256,
            4 => Iirgain::Div128,
            3 => Iirgain::Div64,
            2 => Iirgain::Div32,
            1 => Iirgain::Div16,
            0 => Iirgain::Off,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1024(&self) -> bool {
        *self == Iirgain::Div1024
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div512(&self) -> bool {
        *self == Iirgain::Div512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Iirgain::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Iirgain::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Iirgain::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Iirgain::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Iirgain::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Iirgain::Off
    }
}
#[doc = "Field `IIRGAIN` writer - Internal. Only to be used through TI provided API."]
pub type IirgainW<'a, REG> = crate::FieldWriter<'a, REG, 3, Iirgain, crate::Safe>;
impl<'a, REG> IirgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1024(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div1024)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div512(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iiruseinitial {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Iiruseinitial> for bool {
    #[inline(always)]
    fn from(variant: Iiruseinitial) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IIRUSEINITIAL` reader - Internal. Only to be used through TI provided API."]
pub type IiruseinitialR = crate::BitReader<Iiruseinitial>;
impl IiruseinitialR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iiruseinitial {
        match self.bits {
            true => Iiruseinitial::En,
            false => Iiruseinitial::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Iiruseinitial::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Iiruseinitial::Dis
    }
}
#[doc = "Field `IIRUSEINITIAL` writer - Internal. Only to be used through TI provided API."]
pub type IiruseinitialW<'a, REG> = crate::BitWriter<'a, REG, Iiruseinitial>;
impl<'a, REG> IiruseinitialW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Iiruseinitial::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Iiruseinitial::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Accen> for bool {
    #[inline(always)]
    fn from(variant: Accen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCEN` reader - Internal. Only to be used through TI provided API."]
pub type AccenR = crate::BitReader<Accen>;
impl AccenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accen {
        match self.bits {
            true => Accen::On,
            false => Accen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Accen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Accen::Off
    }
}
#[doc = "Field `ACCEN` writer - Internal. Only to be used through TI provided API."]
pub type AccenW<'a, REG> = crate::BitWriter<'a, REG, Accen>;
impl<'a, REG> AccenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Accperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Per512 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Per256 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Per128 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Per64 = 0,
}
impl From<Accperiod> for u8 {
    #[inline(always)]
    fn from(variant: Accperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Accperiod {
    type Ux = u8;
}
impl crate::IsEnum for Accperiod {}
#[doc = "Field `ACCPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type AccperiodR = crate::FieldReader<Accperiod>;
impl AccperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accperiod {
        match self.bits {
            3 => Accperiod::Per512,
            2 => Accperiod::Per256,
            1 => Accperiod::Per128,
            0 => Accperiod::Per64,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_per512(&self) -> bool {
        *self == Accperiod::Per512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_per256(&self) -> bool {
        *self == Accperiod::Per256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_per128(&self) -> bool {
        *self == Accperiod::Per128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_per64(&self) -> bool {
        *self == Accperiod::Per64
    }
}
#[doc = "Field `ACCPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type AccperiodW<'a, REG> = crate::FieldWriter<'a, REG, 2, Accperiod, crate::Safe>;
impl<'a, REG> AccperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn per512(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Per512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn per256(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Per256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn per128(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Per128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn per64(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Per64)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acccntmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cont = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Acccntmode> for bool {
    #[inline(always)]
    fn from(variant: Acccntmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCCNTMODE` reader - Internal. Only to be used through TI provided API."]
pub type AcccntmodeR = crate::BitReader<Acccntmode>;
impl AcccntmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Acccntmode {
        match self.bits {
            true => Acccntmode::Cont,
            false => Acccntmode::Single,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cont(&self) -> bool {
        *self == Acccntmode::Cont
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Acccntmode::Single
    }
}
#[doc = "Field `ACCCNTMODE` writer - Internal. Only to be used through TI provided API."]
pub type AcccntmodeW<'a, REG> = crate::BitWriter<'a, REG, Acccntmode>;
impl<'a, REG> AcccntmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cont(self) -> &'a mut crate::W<REG> {
        self.variant(Acccntmode::Cont)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Acccntmode::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Focffsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Manual = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Acc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Iir = 0,
}
impl From<Focffsel> for u8 {
    #[inline(always)]
    fn from(variant: Focffsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Focffsel {
    type Ux = u8;
}
impl crate::IsEnum for Focffsel {}
#[doc = "Field `FOCFFSEL` reader - Internal. Only to be used through TI provided API."]
pub type FocffselR = crate::FieldReader<Focffsel>;
impl FocffselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Focffsel> {
        match self.bits {
            2 => Some(Focffsel::Manual),
            1 => Some(Focffsel::Acc),
            0 => Some(Focffsel::Iir),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_manual(&self) -> bool {
        *self == Focffsel::Manual
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Focffsel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iir(&self) -> bool {
        *self == Focffsel::Iir
    }
}
#[doc = "Field `FOCFFSEL` writer - Internal. Only to be used through TI provided API."]
pub type FocffselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Focffsel>;
impl<'a, REG> FocffselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn manual(self) -> &'a mut crate::W<REG> {
        self.variant(Focffsel::Manual)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Focffsel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(self) -> &'a mut crate::W<REG> {
        self.variant(Focffsel::Iir)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finefoesel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Acc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Iir = 0,
}
impl From<Finefoesel> for bool {
    #[inline(always)]
    fn from(variant: Finefoesel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FINEFOESEL` reader - Internal. Only to be used through TI provided API."]
pub type FinefoeselR = crate::BitReader<Finefoesel>;
impl FinefoeselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Finefoesel {
        match self.bits {
            true => Finefoesel::Acc,
            false => Finefoesel::Iir,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Finefoesel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iir(&self) -> bool {
        *self == Finefoesel::Iir
    }
}
#[doc = "Field `FINEFOESEL` writer - Internal. Only to be used through TI provided API."]
pub type FinefoeselW<'a, REG> = crate::BitWriter<'a, REG, Finefoesel>;
impl<'a, REG> FinefoeselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Finefoesel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(self) -> &'a mut crate::W<REG> {
        self.variant(Finefoesel::Iir)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C0c8 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C0c8> for u8 {
    #[inline(always)]
    fn from(variant: C0c8) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C0c8 {
    type Ux = u8;
}
impl crate::IsEnum for C0c8 {}
#[doc = "Field `C0C8` reader - Internal. Only to be used through TI provided API."]
pub type C0c8R = crate::FieldReader<C0c8>;
impl C0c8R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C0c8> {
        match self.bits {
            255 => Some(C0c8::Allones),
            0 => Some(C0c8::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C0c8::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C0c8::Allzeros
    }
}
#[doc = "Field `C0C8` writer - Internal. Only to be used through TI provided API."]
pub type C0c8W<'a, REG> = crate::FieldWriter<'a, REG, 8, C0c8>;
impl<'a, REG> C0c8W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C0c8::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C0c8::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C1c7 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C1c7> for u8 {
    #[inline(always)]
    fn from(variant: C1c7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C1c7 {
    type Ux = u8;
}
impl crate::IsEnum for C1c7 {}
#[doc = "Field `C1C7` reader - Internal. Only to be used through TI provided API."]
pub type C1c7R = crate::FieldReader<C1c7>;
impl C1c7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C1c7> {
        match self.bits {
            255 => Some(C1c7::Allones),
            0 => Some(C1c7::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C1c7::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C1c7::Allzeros
    }
}
#[doc = "Field `C1C7` writer - Internal. Only to be used through TI provided API."]
pub type C1c7W<'a, REG> = crate::FieldWriter<'a, REG, 8, C1c7>;
impl<'a, REG> C1c7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C1c7::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C1c7::Allzeros)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iiren(&self) -> IirenR {
        IirenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirgain(&self) -> IirgainR {
        IirgainR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iiruseinitial(&self) -> IiruseinitialR {
        IiruseinitialR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accen(&self) -> AccenR {
        AccenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accperiod(&self) -> AccperiodR {
        AccperiodR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acccntmode(&self) -> AcccntmodeR {
        AcccntmodeR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn focffsel(&self) -> FocffselR {
        FocffselR::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn finefoesel(&self) -> FinefoeselR {
        FinefoeselR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c0c8(&self) -> C0c8R {
        C0c8R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1c7(&self) -> C1c7R {
        C1c7R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iiren(&mut self) -> IirenW<Demmafi0Demfife0Spec> {
        IirenW::new(self, 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iirgain(&mut self) -> IirgainW<Demmafi0Demfife0Spec> {
        IirgainW::new(self, 1)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iiruseinitial(&mut self) -> IiruseinitialW<Demmafi0Demfife0Spec> {
        IiruseinitialW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accen(&mut self) -> AccenW<Demmafi0Demfife0Spec> {
        AccenW::new(self, 5)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accperiod(&mut self) -> AccperiodW<Demmafi0Demfife0Spec> {
        AccperiodW::new(self, 6)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acccntmode(&mut self) -> AcccntmodeW<Demmafi0Demfife0Spec> {
        AcccntmodeW::new(self, 8)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn focffsel(&mut self) -> FocffselW<Demmafi0Demfife0Spec> {
        FocffselW::new(self, 9)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn finefoesel(&mut self) -> FinefoeselW<Demmafi0Demfife0Spec> {
        FinefoeselW::new(self, 11)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c0c8(&mut self) -> C0c8W<Demmafi0Demfife0Spec> {
        C0c8W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1c7(&mut self) -> C1c7W<Demmafi0Demfife0Spec> {
        C1c7W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi0_demfife0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi0_demfife0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmafi0Demfife0Spec;
impl crate::RegisterSpec for Demmafi0Demfife0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmafi0_demfife0::R`](R) reader structure"]
impl crate::Readable for Demmafi0Demfife0Spec {}
#[doc = "`write(|w| ..)` method takes [`demmafi0_demfife0::W`](W) writer structure"]
impl crate::Writable for Demmafi0Demfife0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMAFI0_DEMFIFE0 to value 0"]
impl crate::Resettable for Demmafi0Demfife0Spec {
    const RESET_VALUE: u32 = 0;
}
