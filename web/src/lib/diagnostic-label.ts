/** Readable check headings; exact engine codes remain available as title/data attributes. */
export function diagnosticLabel(code:string):string {
 if(code.includes('://'))return 'Model relationship check';
 return code.replace(/([a-z\d])([A-Z])/g,'$1 $2');
}
