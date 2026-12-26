// One-shot host plugin loaded only inside the official dsh process.
// Do not request profile, session or authentication details.
export const name = "tokenbar-balance";
export const inject = ["deepseekAccount"];

export async function apply(ctx) {
  // 步骤1：沿用官方查询，只挑选钱包金额和币种。
  const wallets = (items) => items.map(({ currency, balance }) => ({ currency, balance }));
  let result = { status: "failed" };
  try {
    const data = await ctx.deepseekAccount.getBalance({
      version: process.env.TOKENBAR_DSH_VERSION,
      locale: Intl.DateTimeFormat().resolvedOptions().locale,
      timezoneOffsetSeconds: -new Date().getTimezoneOffset() * 60,
    });
    if (data === null) result = { status: "signed-out" };
    else if (data.status === "ready") {
      result = { status: "ready", recharge: wallets(data.value), bonus: wallets(data.bonusWallets) };
    }
  } catch (error) {
    // 步骤2：代理状态优先于超时；只传白名单类型，异常正文和账号信息不出进程。
    const errors = [error, error?.cause];
    const codes = errors.flatMap((e) => [e?.code, e?.status, e?.statusCode, e?.response?.status, e?.response?.statusCode]);
    const diagnostics = errors.flatMap((e) => typeof e === "string" ? [e] : [e?.name, e?.code, e?.message]);
    if (codes.some((code) => code === 407 || code === "407") ||
        diagnostics.some((text) => /\b407\b|proxy authentication/i.test(text))) {
      result.status = "proxy-authentication";
    } else if (diagnostics.some((text) => /timeout|timed out|etimedout/i.test(text))) {
      result.status = "timeout";
    }
  }
  // 步骤3：写完结构化结果后正常退出，由 Rust 区分传输和认证状态。
  process.stdout.write("TOKENBAR_DSH=" + JSON.stringify(result) + "\n", () => process.exit(0));
}
