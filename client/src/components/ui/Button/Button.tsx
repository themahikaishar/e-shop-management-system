import React from "react";

interface IButtonProps {
  text?: string;
  icon?: React.ReactNode;
  icon_pos?: "left" | "right";
  variant?: "primary" | "secondary" | "thirdary";
  size?: "small" | "normal" | "large";
}

export default function Button(props: IButtonProps) {
  //} = { variant: "primary", size: "normal" }) {
  const iconOnly = !props.text && props.icon;

  const styles = {
    container: "",
    container_color: {
      primary: "bg-blue-500",
      secondary: "bg-green-500",
      thirdary: "bg-red-500",
    },
    container_size: {
      normal: "",
      small: "",
      large: "",
    },
    container_radio: iconOnly ? "aspect-square" : "",

    icon: "",
    icon_color: {
      primary: "bg-blue-500",
      secondary: "bg-green-500",
      thirdary: "bg-red-500",
    },
    iconr_size: {
      normal: "",
      small: "",
      large: "",
    },

    text: "",
    text_color: {
      primary: "bg-blue-500",
      secondary: "bg-green-500",
      thirdary: "bg-red-500",
    },
    textr_size: {
      normal: "",
      small: "",
      large: "",
    },
  };

  return (
    <button className={`${styles.container} ${styles.contianer_color[props.variant]} ${styles.container_size[props.size]} ${styles.conatiner_radio}`}>
      {icon && icon_pos == "left" && <props.icon className={`${styles.icon} ${styles.icon_color[props.variant]} ${styles.icon_size[props.size]}`} />}

      {props.text && <span className={`${styles.text} ${styles.text_color[props.variant]} ${styles.text_size[props.size]}`}>{props.text}</span>}

      {icon && icon_pos == "rihgt" && <props.icon className={`${styles.icon} ${styles.icon_color[props.variant]} ${styles.icon_size[props.size]}`} />}
    </button>
  );
}
