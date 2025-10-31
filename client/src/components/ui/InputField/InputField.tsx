export interface IInputFieldProps {
  label?: string;
}


export function InputField(props: IInputFieldProps) {
  return (
    <div className="">
      {props.label && <label className="block mb-4">{props.label}</label>}

      <div className="">
        <input className="" />
      </div>
    </div>
  )
}