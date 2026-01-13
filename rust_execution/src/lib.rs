#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct OrderRequest {
    pub price: f64,
    pub quantity: f64,
    pub leverage: u8,
    pub slippage_bps: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RiskLimits {
    pub max_leverage: u8,
    pub max_slippage_bps: u16,
    pub max_notional: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExecutionDecision {
    pub allow: bool,
    pub reason_code: u8,
    pub notional: f64,
}

pub const REASON_OK: u8 = 0;
pub const REASON_LEVERAGE: u8 = 1;
pub const REASON_SLIPPAGE: u8 = 2;
pub const REASON_NOTIONAL: u8 = 3;

pub fn pre_trade_check(req: OrderRequest, limits: RiskLimits) -> ExecutionDecision {
    let notional = req.price * req.quantity;

    if req.leverage > limits.max_leverage {
        return ExecutionDecision {
            allow: false,
            reason_code: REASON_LEVERAGE,
            notional,
        };
    }

    if req.slippage_bps > limits.max_slippage_bps {
        return ExecutionDecision {
            allow: false,
            reason_code: REASON_SLIPPAGE,
            notional,
        };
    }

    if limits.max_notional > 0.0 && notional > limits.max_notional {
        return ExecutionDecision {
            allow: false,
            reason_code: REASON_NOTIONAL,
            notional,
        };
    }

    ExecutionDecision {
        allow: true,
        reason_code: REASON_OK,
        notional,
    }
}

#[no_mangle]
pub extern "C" fn nexus_pre_trade_check(req: OrderRequest, limits: RiskLimits) -> ExecutionDecision {
    pre_trade_check(req, limits)
}
