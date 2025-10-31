-- MySQL Workbench Forward Engineering

SET @OLD_UNIQUE_CHECKS=@@UNIQUE_CHECKS, UNIQUE_CHECKS=0;
SET @OLD_FOREIGN_KEY_CHECKS=@@FOREIGN_KEY_CHECKS, FOREIGN_KEY_CHECKS=0;
SET @OLD_SQL_MODE=@@SQL_MODE, SQL_MODE='ONLY_FULL_GROUP_BY,STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION';

-- -----------------------------------------------------
-- Schema mydb
-- -----------------------------------------------------
-- -----------------------------------------------------
-- Schema ecommerce-shop-management-system
-- -----------------------------------------------------
DROP SCHEMA IF EXISTS `ecommerce-shop-management-system` ;

-- -----------------------------------------------------
-- Schema ecommerce-shop-management-system
-- -----------------------------------------------------
CREATE SCHEMA IF NOT EXISTS `ecommerce-shop-management-system` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci ;
USE `ecommerce-shop-management-system` ;

-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`brands`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`brands` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `name` VARCHAR(45) NOT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`brands` (`id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`businesses`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`businesses` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `name` VARCHAR(45) NOT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`businesses` (`id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`categories`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`categories` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `name` VARCHAR(45) NOT NULL,
  `parent_id` INT NULL DEFAULT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  CONSTRAINT `categories_parent_id`
    FOREIGN KEY (`parent_id`)
    REFERENCES `ecommerce-shop-management-system`.`categories` (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 4
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`categories` (`id` ASC) VISIBLE;

CREATE INDEX `categories_parent_id_idx` ON `ecommerce-shop-management-system`.`categories` (`parent_id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`products`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`products` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `name` VARCHAR(45) NOT NULL,
  `barcode` VARCHAR(45) NOT NULL,
  `price` FLOAT NOT NULL,
  `category_id` INT NOT NULL,
  `brand_id` INT NOT NULL,
  `is_for_sell` TINYINT NOT NULL,
  `is_disabled` TINYINT NOT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  CONSTRAINT `products_brand_id`
    FOREIGN KEY (`brand_id`)
    REFERENCES `ecommerce-shop-management-system`.`brands` (`id`),
  CONSTRAINT `products_category_id`
    FOREIGN KEY (`category_id`)
    REFERENCES `ecommerce-shop-management-system`.`categories` (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`products` (`id` ASC) VISIBLE;

CREATE INDEX `products_brand_id_idx` ON `ecommerce-shop-management-system`.`products` (`brand_id` ASC) VISIBLE;

CREATE INDEX `products_category_id_idx` ON `ecommerce-shop-management-system`.`products` (`category_id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`suppliers`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`suppliers` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `name` VARCHAR(45) NOT NULL,
  `phone` VARCHAR(45) NULL DEFAULT NULL,
  `email` VARCHAR(45) NULL DEFAULT NULL,
  `location` VARCHAR(45) NULL DEFAULT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`suppliers` (`id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`purchases`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`purchases` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `supplier_id` INT NOT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  CONSTRAINT `purchases_supplier_id`
    FOREIGN KEY (`supplier_id`)
    REFERENCES `ecommerce-shop-management-system`.`suppliers` (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`purchases` (`id` ASC) VISIBLE;

CREATE INDEX `purchases_supplier_id_idx` ON `ecommerce-shop-management-system`.`purchases` (`supplier_id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`purchase_prouducts`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`purchase_prouducts` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `purchase_id` INT NOT NULL,
  `product_id` INT NOT NULL,
  `buying_price` FLOAT NOT NULL,
  `quantity` INT NOT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  CONSTRAINT `purchase_prouducts_product_id`
    FOREIGN KEY (`product_id`)
    REFERENCES `ecommerce-shop-management-system`.`products` (`id`),
  CONSTRAINT `purchase_prouducts_purchase_id`
    FOREIGN KEY (`purchase_id`)
    REFERENCES `ecommerce-shop-management-system`.`purchases` (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`purchase_prouducts` (`id` ASC) VISIBLE;

CREATE INDEX `purchase_prouducts_purchase_id_idx` ON `ecommerce-shop-management-system`.`purchase_prouducts` (`purchase_id` ASC) VISIBLE;

CREATE INDEX `purchase_prouducts_product_id_idx` ON `ecommerce-shop-management-system`.`purchase_prouducts` (`product_id` ASC) VISIBLE;


-- -----------------------------------------------------
-- Table `ecommerce-shop-management-system`.`users`
-- -----------------------------------------------------
CREATE TABLE IF NOT EXISTS `ecommerce-shop-management-system`.`users` (
  `id` INT NOT NULL AUTO_INCREMENT,
  `role` ENUM('Admin', 'Manager', 'Employee') NOT NULL,
  `name` VARCHAR(45) NOT NULL,
  `email` VARCHAR(45) NOT NULL,
  `password` VARCHAR(1000) NOT NULL,
  `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`))
ENGINE = InnoDB
AUTO_INCREMENT = 2
DEFAULT CHARACTER SET = utf8mb4
COLLATE = utf8mb4_0900_ai_ci;

CREATE UNIQUE INDEX `id_UNIQUE` ON `ecommerce-shop-management-system`.`users` (`id` ASC) VISIBLE;


SET SQL_MODE=@OLD_SQL_MODE;
SET FOREIGN_KEY_CHECKS=@OLD_FOREIGN_KEY_CHECKS;
SET UNIQUE_CHECKS=@OLD_UNIQUE_CHECKS;
