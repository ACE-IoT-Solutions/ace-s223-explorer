// Quantitative cross-runtime comparison. State/series tolerances remain unchanged.
import assert from 'node:assert/strict';
const terms=['storageChangeJ','netAdvectionJ','boundaryEnergyJ','couplingHeatJ'];
const residuals=new Set(['energyResidualJ','energyBalanceResidualJ','waterEnergyBalanceResidualJ','combinedEnergyBalanceResidualJ','mixerEnthalpyResidualJ']);
function ledgerScale(object,key){
 if(terms.every(term=>typeof object?.[term]==='number'))return terms.reduce((sum,term)=>sum+Math.abs(object[term]),0);
 const medium=key==='waterEnergyBalanceResidualJ'?'water':key==='energyBalanceResidualJ'?'air':null;
 return (object?.nodeBalances??[]).filter(row=>!medium||row.medium===medium).reduce((sum,row)=>sum+terms.reduce((n,term)=>n+Math.abs(row[term]??0),0),0);
}
export function physicsComparator(){
 let circuitA=null,circuitB=null;
 const stats={residualComparisons:0,maximumResidualDifferenceJ:0,maximumResidualConditioningAllowanceJ:0,maximumOtherToleranceRatio:0};
 function same(a,b,at='trace',parentA=null,parentB=null,key=''){
  if(typeof a==='number'&&typeof b==='number'){
   assert.ok(Number.isFinite(a)&&Number.isFinite(b),`${at}: finite values required`);
   const delta=Math.abs(a-b),ordinary=1e-9+1e-10*Math.max(Math.abs(a),Math.abs(b));let tolerance=ordinary;
   if(residuals.has(key)||terms.includes(key)){
    // Residuals subtract extensive ledgers; a local net-advection term can
    // already have cancelled large throughflows before it is reported. Use
    // the reported circuit ledger scale for a signed energy-ledger conditioning
    // allowance, 8*epsilon*sum(abs(terms)). This is not bit-identity or a
    // formal bound on every hidden accumulation. State/series limits stay strict.
    const circuitKey=parentA?.medium==='water'?'waterEnergyBalanceResidualJ':parentA?.medium==='air'?'energyBalanceResidualJ':key;
    const scale=Math.max(1,ledgerScale(parentA,key),ledgerScale(parentB,key),ledgerScale(circuitA,circuitKey),ledgerScale(circuitB,circuitKey));
    const bound=8*Number.EPSILON*scale;tolerance=Math.max(ordinary,bound);
    if(residuals.has(key))assert.ok(Math.abs(a)<1e-3&&Math.abs(b)<1e-3,`${at}: physical conservation bound1e-3J must hold in both runtimes`);
    for(const [value,parent]of[[a,parentA],[b,parentB]]){
     if(residuals.has(key)&&terms.every(term=>typeof parent?.[term]==='number')){
      const computed=parent.storageChangeJ-parent.netAdvectionJ-parent.boundaryEnergyJ-parent.couplingHeatJ;
      assert.ok(Math.abs(value-computed)<=tolerance,`${at}: residual disagrees with its own ledger terms`);
     }
    }
    stats.residualComparisons++;stats.maximumResidualDifferenceJ=Math.max(stats.maximumResidualDifferenceJ,delta);stats.maximumResidualConditioningAllowanceJ=Math.max(stats.maximumResidualConditioningAllowanceJ,bound);
   }else stats.maximumOtherToleranceRatio=Math.max(stats.maximumOtherToleranceRatio,delta/ordinary);
   assert.ok(delta<=tolerance,`${at}: ${a} != ${b}; difference${delta}, allowed${tolerance}`);
  }else if(Array.isArray(a)&&Array.isArray(b)){
   assert.equal(a.length,b.length,at);a.forEach((value,index)=>same(value,b[index],`${at}[${index}]`));
  }else if(a&&b&&typeof a==='object'&&typeof b==='object'){
   if(Array.isArray(a.nodeBalances)&&Array.isArray(b.nodeBalances)){circuitA=a;circuitB=b;}
   assert.deepEqual(Object.keys(a).sort(),Object.keys(b).sort(),at);for(const child of Object.keys(a))same(a[child],b[child],`${at}.${child}`,a,b,child);
  }else assert.equal(a,b,at);
 }
 return{same,stats};
}
