import React from "react";
import Button from "../Button";

interface ITable<T> {
  name: string;
  descrbiton: string;
  head: string[];
  data: T[];
  renderItem: (date: T, index: number) => React.ReactNode;
}

export function Table<T>(props: ITable<T>) {
  return (
    <div className="">
      {/* Table Header */}
      <div className="">
        {/* Left */}
        <div className="flex-grow">{/* How many data to show with select */}</div>
        {/*  Right */}
        <div className="flex-grow">{/* Search Bar */}</div>
      </div>

      {/* Table */}
      <table className="">
        <caption className="">{props.descrbiton}</caption>

        {/* Table Head */}
        <thead className="">
          {/* Table Row */}
          <tr className="">
            {props.head.map((item) => (
              <th className="" key={item}>
                {item}
              </th>
            ))}
          </tr>
        </thead>

        {/* Table Body */}
        <tbody className="">{props.data.map((item, index) => props.renderItem(item, index))}</tbody>
      </table>

      {/* Table Navigation */}
      <div className="flex items-center justify-center gap-4">
        {/* Previous Button */}
        <Button icon={FaArrowLeft} text="Previous" />

        {/* Page Numbers */}
        <div className="flex"></div>

        {/* Next Button */}
        <Button icon={FaArrowRight} text="Next"/>
      </div>
    </div>
  );
}

interface IRow {
  children: React.ReactNode;
}

export function Row(props: IRow) {
  return <tr className="">{props.children}</tr>;
}

interface ICol {
  children: React.ReactNode;
}

export function Col(props: ICol) {
  return <th className="">{props.children}</th>;
}
