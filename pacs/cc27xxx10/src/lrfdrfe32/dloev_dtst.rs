#[doc = "Register `DLOEV_DTST` reader"]
pub type R = crate::R<DloevDtstSpec>;
#[doc = "Register `DLOEV_DTST` writer"]
pub type W = crate::W<DloevDtstSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sig {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    VarNc15 = 31,
    #[doc = "30: Internal. Only to be used through TI provided API."]
    VarNc14 = 30,
    #[doc = "29: Internal. Only to be used through TI provided API."]
    VarNc13 = 29,
    #[doc = "28: Internal. Only to be used through TI provided API."]
    VarFcphelfsync = 28,
    #[doc = "27: Internal. Only to be used through TI provided API."]
    VarFcphe = 27,
    #[doc = "26: Internal. Only to be used through TI provided API."]
    VarLoopUpdFinecode = 26,
    #[doc = "25: Internal. Only to be used through TI provided API."]
    VarLockFinecode = 25,
    #[doc = "24: Internal. Only to be used through TI provided API."]
    VarMpxCan = 24,
    #[doc = "23: Internal. Only to be used through TI provided API."]
    VarTdcstopStatusTdc = 23,
    #[doc = "22: Internal. Only to be used through TI provided API."]
    VarTdcstopPherr = 22,
    #[doc = "21: Internal. Only to be used through TI provided API."]
    VarPhCompPherrTdcstop = 21,
    #[doc = "20: Internal. Only to be used through TI provided API."]
    VarPhTdccorr = 20,
    #[doc = "19: Internal. Only to be used through TI provided API."]
    VarPhRaw = 19,
    #[doc = "18: Internal. Only to be used through TI provided API."]
    VarPherrLower = 18,
    #[doc = "17: Internal. Only to be used through TI provided API."]
    VarPherrUpper = 17,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    VarNc0 = 16,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    RefNc15 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    RefNc14 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    RefNc13 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    RefNc12 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    RefNc11 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    RefNc10 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    RefNc9 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    RefNc8 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    RefNc7 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    RefNc6 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    RefNc5 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    RefNc4 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    RefNc3 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    RefFerrMag = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    RefFsmcal = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    RefNc0 = 0,
}
impl From<Sig> for u8 {
    #[inline(always)]
    fn from(variant: Sig) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sig {
    type Ux = u8;
}
impl crate::IsEnum for Sig {}
#[doc = "Field `SIG` reader - Internal. Only to be used through TI provided API."]
pub type SigR = crate::FieldReader<Sig>;
impl SigR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sig {
        match self.bits {
            31 => Sig::VarNc15,
            30 => Sig::VarNc14,
            29 => Sig::VarNc13,
            28 => Sig::VarFcphelfsync,
            27 => Sig::VarFcphe,
            26 => Sig::VarLoopUpdFinecode,
            25 => Sig::VarLockFinecode,
            24 => Sig::VarMpxCan,
            23 => Sig::VarTdcstopStatusTdc,
            22 => Sig::VarTdcstopPherr,
            21 => Sig::VarPhCompPherrTdcstop,
            20 => Sig::VarPhTdccorr,
            19 => Sig::VarPhRaw,
            18 => Sig::VarPherrLower,
            17 => Sig::VarPherrUpper,
            16 => Sig::VarNc0,
            15 => Sig::RefNc15,
            14 => Sig::RefNc14,
            13 => Sig::RefNc13,
            12 => Sig::RefNc12,
            11 => Sig::RefNc11,
            10 => Sig::RefNc10,
            9 => Sig::RefNc9,
            8 => Sig::RefNc8,
            7 => Sig::RefNc7,
            6 => Sig::RefNc6,
            5 => Sig::RefNc5,
            4 => Sig::RefNc4,
            3 => Sig::RefNc3,
            2 => Sig::RefFerrMag,
            1 => Sig::RefFsmcal,
            0 => Sig::RefNc0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_nc_15(&self) -> bool {
        *self == Sig::VarNc15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_nc_14(&self) -> bool {
        *self == Sig::VarNc14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_nc_13(&self) -> bool {
        *self == Sig::VarNc13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_fcphelfsync(&self) -> bool {
        *self == Sig::VarFcphelfsync
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_fcphe(&self) -> bool {
        *self == Sig::VarFcphe
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_loop_upd_finecode(&self) -> bool {
        *self == Sig::VarLoopUpdFinecode
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_lock_finecode(&self) -> bool {
        *self == Sig::VarLockFinecode
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_mpx_can(&self) -> bool {
        *self == Sig::VarMpxCan
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_tdcstop_status_tdc(&self) -> bool {
        *self == Sig::VarTdcstopStatusTdc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_tdcstop_pherr(&self) -> bool {
        *self == Sig::VarTdcstopPherr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_ph_comp_pherr_tdcstop(&self) -> bool {
        *self == Sig::VarPhCompPherrTdcstop
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_ph_tdccorr(&self) -> bool {
        *self == Sig::VarPhTdccorr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_ph_raw(&self) -> bool {
        *self == Sig::VarPhRaw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_pherr_lower(&self) -> bool {
        *self == Sig::VarPherrLower
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_pherr_upper(&self) -> bool {
        *self == Sig::VarPherrUpper
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_var_nc_0(&self) -> bool {
        *self == Sig::VarNc0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_15(&self) -> bool {
        *self == Sig::RefNc15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_14(&self) -> bool {
        *self == Sig::RefNc14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_13(&self) -> bool {
        *self == Sig::RefNc13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_12(&self) -> bool {
        *self == Sig::RefNc12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_11(&self) -> bool {
        *self == Sig::RefNc11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_10(&self) -> bool {
        *self == Sig::RefNc10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_9(&self) -> bool {
        *self == Sig::RefNc9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_8(&self) -> bool {
        *self == Sig::RefNc8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_7(&self) -> bool {
        *self == Sig::RefNc7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_6(&self) -> bool {
        *self == Sig::RefNc6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_5(&self) -> bool {
        *self == Sig::RefNc5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_4(&self) -> bool {
        *self == Sig::RefNc4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_3(&self) -> bool {
        *self == Sig::RefNc3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_ferr_mag(&self) -> bool {
        *self == Sig::RefFerrMag
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_fsmcal(&self) -> bool {
        *self == Sig::RefFsmcal
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ref_nc_0(&self) -> bool {
        *self == Sig::RefNc0
    }
}
#[doc = "Field `SIG` writer - Internal. Only to be used through TI provided API."]
pub type SigW<'a, REG> = crate::FieldWriter<'a, REG, 5, Sig, crate::Safe>;
impl<'a, REG> SigW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_nc_15(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarNc15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_nc_14(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarNc14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_nc_13(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarNc13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_fcphelfsync(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarFcphelfsync)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_fcphe(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarFcphe)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_loop_upd_finecode(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarLoopUpdFinecode)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_lock_finecode(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarLockFinecode)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_mpx_can(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarMpxCan)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_tdcstop_status_tdc(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarTdcstopStatusTdc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_tdcstop_pherr(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarTdcstopPherr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_ph_comp_pherr_tdcstop(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarPhCompPherrTdcstop)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_ph_tdccorr(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarPhTdccorr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_ph_raw(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarPhRaw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_pherr_lower(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarPherrLower)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_pherr_upper(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarPherrUpper)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn var_nc_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::VarNc0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_15(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_14(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_13(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_12(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_11(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_10(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_9(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_8(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_7(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_6(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_5(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_4(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_3(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_ferr_mag(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefFerrMag)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_fsmcal(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefFsmcal)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref_nc_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sig::RefNc0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare5> for bool {
    #[inline(always)]
    fn from(variant: Spare5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE5` reader - Internal. Only to be used through TI provided API."]
pub type Spare5R = crate::BitReader<Spare5>;
impl Spare5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare5 {
        match self.bits {
            true => Spare5::One,
            false => Spare5::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare5::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare5::Zero
    }
}
#[doc = "Field `SPARE5` writer - Internal. Only to be used through TI provided API."]
pub type Spare5W<'a, REG> = crate::BitWriter<'a, REG, Spare5>;
impl<'a, REG> Spare5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare5::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare5::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trnseq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Trnseq> for bool {
    #[inline(always)]
    fn from(variant: Trnseq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TRNSEQ` reader - Internal. Only to be used through TI provided API."]
pub type TrnseqR = crate::BitReader<Trnseq>;
impl TrnseqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Trnseq {
        match self.bits {
            true => Trnseq::En,
            false => Trnseq::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Trnseq::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Trnseq::Dis
    }
}
#[doc = "Field `TRNSEQ` writer - Internal. Only to be used through TI provided API."]
pub type TrnseqW<'a, REG> = crate::BitWriter<'a, REG, Trnseq>;
impl<'a, REG> TrnseqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Trnseq::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Trnseq::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reftgldly {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clk1Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk0Per = 0,
}
impl From<Reftgldly> for bool {
    #[inline(always)]
    fn from(variant: Reftgldly) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFTGLDLY` reader - Internal. Only to be used through TI provided API."]
pub type ReftgldlyR = crate::BitReader<Reftgldly>;
impl ReftgldlyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Reftgldly {
        match self.bits {
            true => Reftgldly::Clk1Per,
            false => Reftgldly::Clk0Per,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_1_per(&self) -> bool {
        *self == Reftgldly::Clk1Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_0_per(&self) -> bool {
        *self == Reftgldly::Clk0Per
    }
}
#[doc = "Field `REFTGLDLY` writer - Internal. Only to be used through TI provided API."]
pub type ReftgldlyW<'a, REG> = crate::BitWriter<'a, REG, Reftgldly>;
impl<'a, REG> ReftgldlyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_1_per(self) -> &'a mut crate::W<REG> {
        self.variant(Reftgldly::Clk1Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_0_per(self) -> &'a mut crate::W<REG> {
        self.variant(Reftgldly::Clk0Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Vartgldly {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Clk7Per = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Clk6Per = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Clk5Per = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Clk4Per = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Clk3Per = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Clk2Per = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clk1Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk0Per = 0,
}
impl From<Vartgldly> for u8 {
    #[inline(always)]
    fn from(variant: Vartgldly) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vartgldly {
    type Ux = u8;
}
impl crate::IsEnum for Vartgldly {}
#[doc = "Field `VARTGLDLY` reader - Internal. Only to be used through TI provided API."]
pub type VartgldlyR = crate::FieldReader<Vartgldly>;
impl VartgldlyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Vartgldly {
        match self.bits {
            7 => Vartgldly::Clk7Per,
            6 => Vartgldly::Clk6Per,
            5 => Vartgldly::Clk5Per,
            4 => Vartgldly::Clk4Per,
            3 => Vartgldly::Clk3Per,
            2 => Vartgldly::Clk2Per,
            1 => Vartgldly::Clk1Per,
            0 => Vartgldly::Clk0Per,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_7_per(&self) -> bool {
        *self == Vartgldly::Clk7Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_6_per(&self) -> bool {
        *self == Vartgldly::Clk6Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_5_per(&self) -> bool {
        *self == Vartgldly::Clk5Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_4_per(&self) -> bool {
        *self == Vartgldly::Clk4Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_3_per(&self) -> bool {
        *self == Vartgldly::Clk3Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_2_per(&self) -> bool {
        *self == Vartgldly::Clk2Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_1_per(&self) -> bool {
        *self == Vartgldly::Clk1Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk_0_per(&self) -> bool {
        *self == Vartgldly::Clk0Per
    }
}
#[doc = "Field `VARTGLDLY` writer - Internal. Only to be used through TI provided API."]
pub type VartgldlyW<'a, REG> = crate::FieldWriter<'a, REG, 3, Vartgldly, crate::Safe>;
impl<'a, REG> VartgldlyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_7_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk7Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_6_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk6Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_5_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk5Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_4_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk4Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_3_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk3Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_2_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk2Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_1_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk1Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk_0_per(self) -> &'a mut crate::W<REG> {
        self.variant(Vartgldly::Clk0Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare11 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare11> for u8 {
    #[inline(always)]
    fn from(variant: Spare11) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare11 {
    type Ux = u8;
}
impl crate::IsEnum for Spare11 {}
#[doc = "Field `SPARE11` reader - Internal. Only to be used through TI provided API."]
pub type Spare11R = crate::FieldReader<Spare11>;
impl Spare11R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare11> {
        match self.bits {
            15 => Some(Spare11::Allones),
            0 => Some(Spare11::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare11::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare11::Allzeros
    }
}
#[doc = "Field `SPARE11` writer - Internal. Only to be used through TI provided API."]
pub type Spare11W<'a, REG> = crate::FieldWriter<'a, REG, 4, Spare11>;
impl<'a, REG> Spare11W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare11::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare11::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<State> for u8 {
    #[inline(always)]
    fn from(variant: State) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for State {
    type Ux = u8;
}
impl crate::IsEnum for State {}
#[doc = "Field `STATE` reader - Internal. Only to be used through TI provided API."]
pub type StateR = crate::FieldReader<State>;
impl StateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<State> {
        match self.bits {
            15 => Some(State::Allones),
            0 => Some(State::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == State::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == State::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fcblwthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Fcblwthr> for bool {
    #[inline(always)]
    fn from(variant: Fcblwthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FCBLWTHR` reader - Internal. Only to be used through TI provided API."]
pub type FcblwthrR = crate::BitReader<Fcblwthr>;
impl FcblwthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fcblwthr {
        match self.bits {
            true => Fcblwthr::One,
            false => Fcblwthr::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fcblwthr::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fcblwthr::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fcabvthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Fcabvthr> for bool {
    #[inline(always)]
    fn from(variant: Fcabvthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FCABVTHR` reader - Internal. Only to be used through TI provided API."]
pub type FcabvthrR = crate::BitReader<Fcabvthr>;
impl FcabvthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fcabvthr {
        match self.bits {
            true => Fcabvthr::One,
            false => Fcabvthr::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fcabvthr::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fcabvthr::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lol {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Lol::One,
            false => Lol::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Lol::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Lol::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Lock::One,
            false => Lock::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Lock::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Lock::Zero
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sig(&self) -> SigR {
        SigR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare5(&self) -> Spare5R {
        Spare5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trnseq(&self) -> TrnseqR {
        TrnseqR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reftgldly(&self) -> ReftgldlyR {
        ReftgldlyR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vartgldly(&self) -> VartgldlyR {
        VartgldlyR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare11(&self) -> Spare11R {
        Spare11R::new(((self.bits >> 11) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcblwthr(&self) -> FcblwthrR {
        FcblwthrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcabvthr(&self) -> FcabvthrR {
        FcabvthrR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lol(&self) -> LolR {
        LolR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lock(&self) -> LockR {
        LockR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sig(&mut self) -> SigW<DloevDtstSpec> {
        SigW::new(self, 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare5(&mut self) -> Spare5W<DloevDtstSpec> {
        Spare5W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trnseq(&mut self) -> TrnseqW<DloevDtstSpec> {
        TrnseqW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn reftgldly(&mut self) -> ReftgldlyW<DloevDtstSpec> {
        ReftgldlyW::new(self, 7)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vartgldly(&mut self) -> VartgldlyW<DloevDtstSpec> {
        VartgldlyW::new(self, 8)
    }
    #[doc = "Bits 11:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare11(&mut self) -> Spare11W<DloevDtstSpec> {
        Spare11W::new(self, 11)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloev_dtst::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dloev_dtst::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DloevDtstSpec;
impl crate::RegisterSpec for DloevDtstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dloev_dtst::R`](R) reader structure"]
impl crate::Readable for DloevDtstSpec {}
#[doc = "`write(|w| ..)` method takes [`dloev_dtst::W`](W) writer structure"]
impl crate::Writable for DloevDtstSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DLOEV_DTST to value 0"]
impl crate::Resettable for DloevDtstSpec {
    const RESET_VALUE: u32 = 0;
}
