// Pop immediately after issuing GPU calls. Leaving a scope open across an
// await would also catch unrelated work from the still-active Classic frame.
function scoped(device,issue) {
  device.pushErrorScope('out-of-memory');
  device.pushErrorScope('validation');
  let value;
  try { value=issue(); }
  catch(error) {
    void device.popErrorScope().catch(()=>{});
    void device.popErrorScope().catch(()=>{});
    throw error;
  }
  const done=Promise.all([device.popErrorScope(),device.popErrorScope()]).then(errors=>{
    const failure=errors.find(Boolean);
    if(failure) throw Error(failure.message);
  });
  return {value,done};
}

export async function checked(device,issue) {
  const {value,done}=scoped(device,issue);
  const [result]=await Promise.all([value,done]);
  return result;
}

// Frame submission must stay synchronous while Game lends the typed arrays.
// Roll back at the next boundary on an asynchronous allocation/validation error.
export function guardFrame(owner,issue) {
  const {value,done}=scoped(owner.env.device,issue);
  done.catch(error=>{owner.failed??=error});
  return value;
}
