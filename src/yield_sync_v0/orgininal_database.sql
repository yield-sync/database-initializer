-- MySQL dump 10.13  Distrib 8.0.44, for Linux (x86_64)
--
-- Host: centerbeam.proxy.rlwy.net    Database: yield_sync
-- ------------------------------------------------------
-- Server version	9.4.0

/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!50503 SET NAMES utf8mb4 */;
/*!40103 SET @OLD_TIME_ZONE=@@TIME_ZONE */;
/*!40103 SET TIME_ZONE='+00:00' */;
/*!40014 SET @OLD_UNIQUE_CHECKS=@@UNIQUE_CHECKS, UNIQUE_CHECKS=0 */;
/*!40014 SET @OLD_FOREIGN_KEY_CHECKS=@@FOREIGN_KEY_CHECKS, FOREIGN_KEY_CHECKS=0 */;
/*!40101 SET @OLD_SQL_MODE=@@SQL_MODE, SQL_MODE='NO_AUTO_VALUE_ON_ZERO' */;
/*!40111 SET @OLD_SQL_NOTES=@@SQL_NOTES, SQL_NOTES=0 */;

--
-- Table structure for table `cryptocurrency`
--

DROP TABLE IF EXISTS `cryptocurrency`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `cryptocurrency` (
  `id` varchar(255) NOT NULL,
  `symbol` varchar(50) NOT NULL,
  `name` varchar(100) NOT NULL,
  `industry` varchar(255) NOT NULL,
  `sector` varchar(255) NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `id` (`id`),
  KEY `industry` (`industry`),
  KEY `sector` (`sector`),
  CONSTRAINT `cryptocurrency_ibfk_1` FOREIGN KEY (`industry`) REFERENCES `industry` (`industry`) ON DELETE CASCADE,
  CONSTRAINT `cryptocurrency_ibfk_2` FOREIGN KEY (`sector`) REFERENCES `sector` (`sector`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `cryptocurrency_platform`
--

DROP TABLE IF EXISTS `cryptocurrency_platform`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `cryptocurrency_platform` (
  `id` int NOT NULL AUTO_INCREMENT,
  `cryptocurrency_id` varchar(255) NOT NULL,
  `platform` varchar(50) NOT NULL,
  `address` varchar(100) NOT NULL,
  PRIMARY KEY (`id`),
  KEY `cryptocurrency_id` (`cryptocurrency_id`),
  CONSTRAINT `cryptocurrency_platform_ibfk_1` FOREIGN KEY (`cryptocurrency_id`) REFERENCES `cryptocurrency` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `industry`
--

DROP TABLE IF EXISTS `industry`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `industry` (
  `industry` varchar(255) NOT NULL,
  PRIMARY KEY (`industry`),
  UNIQUE KEY `industry` (`industry`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `portfolio`
--

DROP TABLE IF EXISTS `portfolio`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `portfolio` (
  `id` int NOT NULL AUTO_INCREMENT,
  `user_id` int NOT NULL,
  `name` varchar(255) NOT NULL,
  `created` datetime DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  KEY `user_id` (`user_id`),
  CONSTRAINT `portfolio_ibfk_1` FOREIGN KEY (`user_id`) REFERENCES `user` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB AUTO_INCREMENT=5 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `portfolio_allocation_sector`
--

DROP TABLE IF EXISTS `portfolio_allocation_sector`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `portfolio_allocation_sector` (
  `id` int NOT NULL AUTO_INCREMENT,
  `portfolio_id` int NOT NULL,
  `sector` varchar(255) NOT NULL,
  `percent_allocation` decimal(5,2) NOT NULL DEFAULT '0.00',
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_portfolio_sector` (`portfolio_id`,`sector`),
  KEY `sector` (`sector`),
  CONSTRAINT `portfolio_allocation_sector_ibfk_1` FOREIGN KEY (`portfolio_id`) REFERENCES `portfolio` (`id`) ON DELETE CASCADE,
  CONSTRAINT `portfolio_allocation_sector_ibfk_2` FOREIGN KEY (`sector`) REFERENCES `sector` (`sector`) ON DELETE CASCADE,
  CONSTRAINT `portfolio_allocation_sector_chk_1` CHECK ((`percent_allocation` between 0.00 and 100.00))
) ENGINE=InnoDB AUTO_INCREMENT=16 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `portfolio_asset`
--

DROP TABLE IF EXISTS `portfolio_asset`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `portfolio_asset` (
  `id` int NOT NULL AUTO_INCREMENT,
  `portfolio_id` int NOT NULL,
  `cryptocurrency_id` varchar(255) DEFAULT NULL,
  `stock_cik` varchar(12) DEFAULT NULL,
  `percent_allocation` decimal(5,2) NOT NULL DEFAULT '0.00',
  `balance` decimal(20,8) NOT NULL DEFAULT '0.00000000',
  `created` datetime DEFAULT CURRENT_TIMESTAMP,
  `sector_override` varchar(255) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_portfolio_cryptocurrency` (`portfolio_id`,`cryptocurrency_id`),
  UNIQUE KEY `unique_portfolio_stock` (`portfolio_id`,`stock_cik`),
  KEY `cryptocurrency_id` (`cryptocurrency_id`),
  KEY `stock_cik` (`stock_cik`),
  KEY `sector_override` (`sector_override`),
  CONSTRAINT `portfolio_asset_ibfk_1` FOREIGN KEY (`portfolio_id`) REFERENCES `portfolio` (`id`) ON DELETE CASCADE,
  CONSTRAINT `portfolio_asset_ibfk_2` FOREIGN KEY (`cryptocurrency_id`) REFERENCES `cryptocurrency` (`id`) ON DELETE CASCADE,
  CONSTRAINT `portfolio_asset_ibfk_3` FOREIGN KEY (`stock_cik`) REFERENCES `stock` (`cik`) ON DELETE CASCADE,
  CONSTRAINT `portfolio_asset_ibfk_4` FOREIGN KEY (`sector_override`) REFERENCES `sector` (`sector`) ON DELETE CASCADE,
  CONSTRAINT `portfolio_asset_chk_1` CHECK ((`percent_allocation` between 0.00 and 100.00)),
  CONSTRAINT `portfolio_asset_chk_2` CHECK ((`balance` >= 0))
) ENGINE=InnoDB AUTO_INCREMENT=5 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
/*!50003 SET @saved_cs_client      = @@character_set_client */ ;
/*!50003 SET @saved_cs_results     = @@character_set_results */ ;
/*!50003 SET @saved_col_connection = @@collation_connection */ ;
/*!50003 SET character_set_client  = utf8mb4 */ ;
/*!50003 SET character_set_results = utf8mb4 */ ;
/*!50003 SET collation_connection  = utf8mb4_unicode_ci */ ;
/*!50003 SET @saved_sql_mode       = @@sql_mode */ ;
/*!50003 SET sql_mode              = 'IGNORE_SPACE,ONLY_FULL_GROUP_BY,STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION' */ ;
DELIMITER ;;
/*!50003 CREATE*/ /*!50017 DEFINER=`root`@`%`*/ /*!50003 TRIGGER `before_insert_portfolio_asset` BEFORE INSERT ON `portfolio_asset` FOR EACH ROW BEGIN
			DECLARE total_allocation INT;

			SELECT COALESCE(SUM(percent_allocation), 0)
			INTO total_allocation
			FROM portfolio_asset
			WHERE portfolio_id = NEW.portfolio_id;

			IF total_allocation + NEW.percent_allocation > 100 THEN
				SIGNAL SQLSTATE '45000'
				SET MESSAGE_TEXT = '[before insert] Total percent allocation for the portfolio exceeds 100';
			END IF;
		END */;;
DELIMITER ;
/*!50003 SET sql_mode              = @saved_sql_mode */ ;
/*!50003 SET character_set_client  = @saved_cs_client */ ;
/*!50003 SET character_set_results = @saved_cs_results */ ;
/*!50003 SET collation_connection  = @saved_col_connection */ ;
/*!50003 SET @saved_cs_client      = @@character_set_client */ ;
/*!50003 SET @saved_cs_results     = @@character_set_results */ ;
/*!50003 SET @saved_col_connection = @@collation_connection */ ;
/*!50003 SET character_set_client  = utf8mb4 */ ;
/*!50003 SET character_set_results = utf8mb4 */ ;
/*!50003 SET collation_connection  = utf8mb4_unicode_ci */ ;
/*!50003 SET @saved_sql_mode       = @@sql_mode */ ;
/*!50003 SET sql_mode              = 'IGNORE_SPACE,ONLY_FULL_GROUP_BY,STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION' */ ;
DELIMITER ;;
/*!50003 CREATE*/ /*!50017 DEFINER=`root`@`%`*/ /*!50003 TRIGGER `before_update_portfolio_asset` BEFORE UPDATE ON `portfolio_asset` FOR EACH ROW BEGIN
			DECLARE total_allocation INT;

			SELECT COALESCE(SUM(percent_allocation), 0)
			INTO total_allocation
			FROM portfolio_asset
			WHERE portfolio_id = NEW.portfolio_id AND id != OLD.id;

			IF total_allocation + NEW.percent_allocation > 100 THEN
				SIGNAL SQLSTATE '45000'
				SET MESSAGE_TEXT = '[before update] Total percent allocation for the portfolio exceeds 100';
			END IF;
		END */;;
DELIMITER ;
/*!50003 SET sql_mode              = @saved_sql_mode */ ;
/*!50003 SET character_set_client  = @saved_cs_client */ ;
/*!50003 SET character_set_results = @saved_cs_results */ ;
/*!50003 SET collation_connection  = @saved_col_connection */ ;

--
-- Table structure for table `query_cryptocurrency`
--

DROP TABLE IF EXISTS `query_cryptocurrency`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `query_cryptocurrency` (
  `id` int NOT NULL AUTO_INCREMENT,
  `query` varchar(10) NOT NULL,
  `last_updated` datetime NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_query` (`query`)
) ENGINE=InnoDB AUTO_INCREMENT=5 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `recovery`
--

DROP TABLE IF EXISTS `recovery`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `recovery` (
  `id` int NOT NULL AUTO_INCREMENT,
  `user_id` int NOT NULL,
  `pin` char(6) NOT NULL,
  `attempts` tinyint unsigned NOT NULL DEFAULT '0',
  `created` datetime DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `user_id` (`user_id`),
  CONSTRAINT `recovery_ibfk_1` FOREIGN KEY (`user_id`) REFERENCES `user` (`id`) ON DELETE CASCADE,
  CONSTRAINT `recovery_chk_1` CHECK ((char_length(`pin`) = 6)),
  CONSTRAINT `recovery_chk_2` CHECK ((`attempts` <= 3))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `sector`
--

DROP TABLE IF EXISTS `sector`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sector` (
  `sector` varchar(255) NOT NULL,
  PRIMARY KEY (`sector`),
  UNIQUE KEY `sector` (`sector`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock`
--

DROP TABLE IF EXISTS `stock`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock` (
  `cik` varchar(12) NOT NULL,
  `symbol` varchar(12) NOT NULL,
  `exchange` varchar(10) NOT NULL,
  `industry` varchar(255) NOT NULL,
  `name` varchar(255) NOT NULL,
  `sector` varchar(255) NOT NULL,
  `address` varchar(255) DEFAULT NULL,
  `ceo` varchar(255) DEFAULT NULL,
  `city` varchar(255) DEFAULT NULL,
  `country` varchar(255) DEFAULT NULL,
  `full_time_employees` varchar(255) DEFAULT NULL,
  `ipo_date` varchar(255) DEFAULT NULL,
  `is_etf` varchar(255) DEFAULT NULL,
  `phone` varchar(255) DEFAULT NULL,
  `price_on_refresh` decimal(12,6) NOT NULL DEFAULT '0.000000',
  `state` varchar(255) DEFAULT NULL,
  `website` varchar(255) DEFAULT NULL,
  `zip` varchar(255) DEFAULT NULL,
  `share_class_shares_outstanding` bigint NOT NULL DEFAULT '0',
  `weighted_shares_outstanding` bigint NOT NULL DEFAULT '0',
  `description` text,
  `refreshed_on` timestamp NULL DEFAULT NULL,
  PRIMARY KEY (`cik`),
  UNIQUE KEY `cik` (`cik`),
  UNIQUE KEY `symbol` (`symbol`),
  KEY `sector` (`sector`),
  KEY `industry` (`industry`),
  CONSTRAINT `stock_ibfk_1` FOREIGN KEY (`sector`) REFERENCES `sector` (`sector`) ON DELETE CASCADE,
  CONSTRAINT `stock_ibfk_2` FOREIGN KEY (`industry`) REFERENCES `industry` (`industry`) ON DELETE CASCADE,
  CONSTRAINT `stock_chk_1` CHECK ((`exchange` in (_utf8mb4'NASDAQ',_utf8mb4'NYSE',_utf8mb4'AMEX',_utf8mb4'XNAS',_utf8mb4'XNYS',_utf8mb4'XASE',_utf8mb4'ARCX',_utf8mb4'BATS',_utf8mb4'OTC',_utf8mb4'OTCQX',_utf8mb4'OTCQB',_utf8mb4'OTC Pink',_utf8mb4'OTCBB',_utf8mb4'TSX',_utf8mb4'TSXV',_utf8mb4'CSE',_utf8mb4'FRA',_utf8mb4'ETR',_utf8mb4'SWX',_utf8mb4'LSE',_utf8mb4'ASX',_utf8mb4'JSE',_utf8mb4'HKEX',_utf8mb4'SSE',_utf8mb4'SZSE',_utf8mb4'TSE',_utf8mb4'KRX',_utf8mb4'SGX',_utf8mb4'NSE',_utf8mb4'BSE')))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_candle_1440m`
--

DROP TABLE IF EXISTS `stock_candle_1440m`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_candle_1440m` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `symbol` varchar(16) NOT NULL,
  `open` double NOT NULL,
  `close` double NOT NULL,
  `high` double NOT NULL,
  `low` double NOT NULL,
  `volume` bigint NOT NULL,
  `start` datetime NOT NULL,
  `end` datetime NOT NULL,
  `unix_ms_start` bigint NOT NULL,
  `unix_ms_end` bigint NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_candle` (`symbol`,`unix_ms_start`)
) ENGINE=InnoDB AUTO_INCREMENT=446214 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_candle_15m`
--

DROP TABLE IF EXISTS `stock_candle_15m`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_candle_15m` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `symbol` varchar(16) NOT NULL,
  `open` double NOT NULL,
  `close` double NOT NULL,
  `high` double NOT NULL,
  `low` double NOT NULL,
  `volume` bigint NOT NULL,
  `start` datetime NOT NULL,
  `end` datetime NOT NULL,
  `unix_ms_start` bigint NOT NULL,
  `unix_ms_end` bigint NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_candle` (`symbol`,`unix_ms_start`)
) ENGINE=InnoDB AUTO_INCREMENT=14684054 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_candle_1m`
--

DROP TABLE IF EXISTS `stock_candle_1m`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_candle_1m` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `symbol` varchar(16) NOT NULL,
  `open` double NOT NULL,
  `close` double NOT NULL,
  `high` double NOT NULL,
  `low` double NOT NULL,
  `volume` bigint NOT NULL,
  `start` datetime NOT NULL,
  `end` datetime NOT NULL,
  `unix_ms_start` bigint NOT NULL,
  `unix_ms_end` bigint NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_candle` (`symbol`,`unix_ms_start`)
) ENGINE=InnoDB AUTO_INCREMENT=112629306 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_candle_3m`
--

DROP TABLE IF EXISTS `stock_candle_3m`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_candle_3m` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `symbol` varchar(16) NOT NULL,
  `open` double NOT NULL,
  `close` double NOT NULL,
  `high` double NOT NULL,
  `low` double NOT NULL,
  `volume` bigint NOT NULL,
  `start` datetime NOT NULL,
  `end` datetime NOT NULL,
  `unix_ms_start` bigint NOT NULL,
  `unix_ms_end` bigint NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_candle` (`symbol`,`unix_ms_start`)
) ENGINE=InnoDB AUTO_INCREMENT=47770961 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_candle_5m`
--

DROP TABLE IF EXISTS `stock_candle_5m`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_candle_5m` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `symbol` varchar(16) NOT NULL,
  `open` double NOT NULL,
  `close` double NOT NULL,
  `high` double NOT NULL,
  `low` double NOT NULL,
  `volume` bigint NOT NULL,
  `start` datetime NOT NULL,
  `end` datetime NOT NULL,
  `unix_ms_start` bigint NOT NULL,
  `unix_ms_end` bigint NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_candle` (`symbol`,`unix_ms_start`)
) ENGINE=InnoDB AUTO_INCREMENT=35732981 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_candle_60m`
--

DROP TABLE IF EXISTS `stock_candle_60m`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_candle_60m` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `symbol` varchar(16) NOT NULL,
  `open` double NOT NULL,
  `close` double NOT NULL,
  `high` double NOT NULL,
  `low` double NOT NULL,
  `volume` bigint NOT NULL,
  `start` datetime NOT NULL,
  `end` datetime NOT NULL,
  `unix_ms_start` bigint NOT NULL,
  `unix_ms_end` bigint NOT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_candle` (`symbol`,`unix_ms_start`)
) ENGINE=InnoDB AUTO_INCREMENT=5071777 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_earnings`
--

DROP TABLE IF EXISTS `stock_earnings`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_earnings` (
  `cik` varchar(12) NOT NULL,
  `report_date` date NOT NULL,
  `eps_estimated` decimal(12,6) DEFAULT NULL,
  `eps_actual` decimal(12,6) DEFAULT NULL,
  `revenue_estimated` bigint DEFAULT NULL,
  `revenue_actual` bigint DEFAULT NULL,
  PRIMARY KEY (`cik`,`report_date`),
  CONSTRAINT `stock_earnings_ibfk_1` FOREIGN KEY (`cik`) REFERENCES `stock` (`cik`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_financials`
--

DROP TABLE IF EXISTS `stock_financials`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_financials` (
  `id` bigint unsigned NOT NULL AUTO_INCREMENT,
  `cik` varchar(12) NOT NULL,
  `company_name` varchar(255) NOT NULL,
  `fiscal_year` varchar(4) NOT NULL,
  `fiscal_period` varchar(10) NOT NULL,
  `filing_date` date NOT NULL,
  `start_date` date DEFAULT NULL,
  `end_date` date DEFAULT NULL,
  `source_filing_url` varchar(512) DEFAULT NULL,
  `source_filing_file_url` varchar(512) DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `unique_cik_period` (`cik`,`fiscal_year`,`fiscal_period`),
  CONSTRAINT `stock_financials_ibfk_1` FOREIGN KEY (`cik`) REFERENCES `stock` (`cik`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_financials_balance_sheet`
--

DROP TABLE IF EXISTS `stock_financials_balance_sheet`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_financials_balance_sheet` (
  `id` bigint unsigned NOT NULL AUTO_INCREMENT,
  `financial_report_id` bigint unsigned NOT NULL,
  `assets` bigint DEFAULT NULL,
  `current_assets` bigint DEFAULT NULL,
  `noncurrent_assets` bigint DEFAULT NULL,
  `liabilities` bigint DEFAULT NULL,
  `current_liabilities` bigint DEFAULT NULL,
  `noncurrent_liabilities` bigint DEFAULT NULL,
  `equity` bigint DEFAULT NULL,
  `equity_attributable_to_parent` bigint DEFAULT NULL,
  `equity_attributable_to_noncontrolling_interest` bigint DEFAULT NULL,
  `liabilities_and_equity` bigint DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  KEY `financial_report_id` (`financial_report_id`),
  CONSTRAINT `stock_financials_balance_sheet_ibfk_1` FOREIGN KEY (`financial_report_id`) REFERENCES `stock_financials` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_financials_cash_flow_statement`
--

DROP TABLE IF EXISTS `stock_financials_cash_flow_statement`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_financials_cash_flow_statement` (
  `id` bigint unsigned NOT NULL AUTO_INCREMENT,
  `financial_report_id` bigint unsigned NOT NULL,
  `net_cash_flow` bigint DEFAULT NULL,
  `net_cash_flow_from_operating_activities` bigint DEFAULT NULL,
  `net_cash_flow_from_investing_activities` bigint DEFAULT NULL,
  `net_cash_flow_from_financing_activities` bigint DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  KEY `financial_report_id` (`financial_report_id`),
  CONSTRAINT `stock_financials_cash_flow_statement_ibfk_1` FOREIGN KEY (`financial_report_id`) REFERENCES `stock_financials` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `stock_financials_income_statement`
--

DROP TABLE IF EXISTS `stock_financials_income_statement`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `stock_financials_income_statement` (
  `id` bigint unsigned NOT NULL AUTO_INCREMENT,
  `financial_report_id` bigint unsigned NOT NULL,
  `revenues` bigint DEFAULT NULL,
  `gross_profit` bigint DEFAULT NULL,
  `operating_expenses` bigint DEFAULT NULL,
  `operating_income_loss` bigint DEFAULT NULL,
  `net_income_loss` bigint DEFAULT NULL,
  `basic_earnings_per_share` decimal(10,4) DEFAULT NULL,
  `diluted_earnings_per_share` decimal(10,4) DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  KEY `financial_report_id` (`financial_report_id`),
  CONSTRAINT `stock_financials_income_statement_ibfk_1` FOREIGN KEY (`financial_report_id`) REFERENCES `stock_financials` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `user`
--

DROP TABLE IF EXISTS `user`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `user` (
  `id` int NOT NULL AUTO_INCREMENT,
  `email` varchar(255) NOT NULL,
  `password` varchar(255) NOT NULL,
  `admin` bit(1) DEFAULT b'0',
  `verified` bit(1) DEFAULT b'0',
  `created` datetime DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `email` (`email`)
) ENGINE=InnoDB AUTO_INCREMENT=2 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Table structure for table `verification`
--

DROP TABLE IF EXISTS `verification`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `verification` (
  `id` int NOT NULL AUTO_INCREMENT,
  `user_id` int NOT NULL,
  `pin` char(6) NOT NULL,
  `attempts` tinyint unsigned NOT NULL DEFAULT '0',
  `created` datetime DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `user_id` (`user_id`),
  CONSTRAINT `verification_ibfk_1` FOREIGN KEY (`user_id`) REFERENCES `user` (`id`) ON DELETE CASCADE,
  CONSTRAINT `verification_chk_1` CHECK ((char_length(`pin`) = 6)),
  CONSTRAINT `verification_chk_2` CHECK ((`attempts` <= 3))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
/*!40101 SET character_set_client = @saved_cs_client */;
/*!40103 SET TIME_ZONE=@OLD_TIME_ZONE */;

/*!40101 SET SQL_MODE=@OLD_SQL_MODE */;
/*!40014 SET FOREIGN_KEY_CHECKS=@OLD_FOREIGN_KEY_CHECKS */;
/*!40014 SET UNIQUE_CHECKS=@OLD_UNIQUE_CHECKS */;
/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
/*!40111 SET SQL_NOTES=@OLD_SQL_NOTES */;

-- Dump completed on 2025-12-28 15:53:34
